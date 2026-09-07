use avian3d::prelude::*;
use bevy::prelude::*;

use lightyear::prelude::{
    Connected, ControlledBy, InterpolationTarget, NetworkTarget, RemoteId, Replicate,
    input::native::ActionState, server::ClientOf,
};

use crate::{
    plugins::{
        AbilityId, AbilityLoadout, AttackBonuses, AutoAttackState, BuffBonuses, CharacterStats,
        Combatant, EquipmentItemKind, EquipmentState, EquippedItem, Faith, Health, InventoryItem,
        InventoryState, ItemId, Player, PlayerOwner, StatBonuses, TalentBonuses, TemporaryBonuses,
        WeaponHandedness, WeaponKind, WeaponStats,
    },
    shared::{
        ActorProfile, CurrentTarget, NetworkPlayer, NetworkTransform, PlayerClass, PlayerInput,
        PlayerProfile, TargetableId, apply_player_movement,
    },
};

use crate::server::combat::AbilityCooldowns;

use super::combat::{CombatActionState, CombatRecovery, PendingOffensiveAbility, QueuedAbility};

/// Spawns an authoritative physics player when a client connects.
pub(super) fn spawn_player_for_client(
    trigger: On<Add, Connected>,
    clients: Query<&RemoteId, With<ClientOf>>,
    mut commands: Commands,
) {
    let connection_entity = trigger.entity;

    let Ok(remote_id) = clients.get(connection_entity) else {
        return;
    };

    let initial_transform = Transform::from_xyz(0.0, 15.0, 0.0);

    // For players, use the network peer ID as the stable
    // targetable gameplay ID.
    //
    // NPCs/enemies can use separately allocated IDs later.
    let targetable_id = TargetableId(match remote_id.0 {
        lightyear::prelude::PeerId::Netcode(id) => id,
        _ => {
            warn!(
                "SERVER: unsupported PeerId for targetable player: {:?}",
                remote_id.0
            );

            return;
        }
    });

    let player_entity = commands
        .spawn((
            Combatant,
            Player,
            NetworkPlayer(remote_id.0),
            PlayerOwner(remote_id.0),
            ActorProfile {
                display_name: format!("Player {}", targetable_id.0,),
            },
            PlayerProfile {
                class: PlayerClass::Templar,
            },
            targetable_id,
            CurrentTarget::default(),
            Faith::default(),
            Health::new(100.0),
            initial_transform,
            GlobalTransform::default(),
            NetworkTransform::from_transform(&initial_transform),
        ))
        .id();

    let equipment = EquipmentState::default();

    let mut inventory = InventoryState::default();

    inventory.gold = 125_500;

    // Put a 4-slot bag item into the first backpack slot.
    // It is not equipped yet.
    inventory.backpack[0] = Some(InventoryItem::bag(4));

    let training_bow = EquippedItem::new(
        ItemId(3),
        "Training Bow",
        EquipmentItemKind::Weapon(WeaponKind::Bow),
    )
    .with_weapon_stats(WeaponStats {
        minimum_damage: 9.0,
        maximum_damage: 14.0,

        // Four combat ticks:
        // 2.4 / 0.6 = 4.
        attack_speed_seconds: 2.4,

        maximum_range: 30.0,

        handedness: WeaponHandedness::TwoHanded,
    })
    .with_bonuses(StatBonuses {
        attack: AttackBonuses {
            ranged: 5.0,
            ..default()
        },

        ranged_damage: 2.0,

        ..default()
    });

    let bow_slot = inventory
        .add_item(InventoryItem::equipment(training_bow))
        .expect("starter inventory should have room for Training Bow");

    info!(
        "SERVER INVENTORY: added Training Bow to combined slot {}",
        bow_slot,
    );

    let bag_result = inventory.equip_bag_from_backpack(0, 0);

    info!(
        "SERVER INVENTORY BAG TEST: result={:?}, \
     total_capacity={}, \
     occupied={}, \
     free={}",
        bag_result,
        inventory.capacity(),
        inventory.occupied_slots(),
        inventory.free_slots(),
    );

    info!(
        "SERVER INVENTORY: base_capacity={}, \
     total_capacity={}, \
     occupied={}, \
     free={}, \
     gold={}",
        inventory.backpack.len(),
        inventory.capacity(),
        inventory.occupied_slots(),
        inventory.free_slots(),
        inventory.gold,
    );

    commands.entity(player_entity).insert((
        AbilityLoadout::new([
            AbilityId::AutoAttack,
            AbilityId::RighteousStrike,
            AbilityId::Block,
            AbilityId::Dodge,
            AbilityId::Parry,
            AbilityId::Challenge,
            AbilityId::Smite,
        ]),
        equipment,
        inventory,
        CharacterStats::default(),
        AutoAttackState::default(),
        CombatRecovery::default(),
        CombatActionState::default(),
        QueuedAbility::default(),
        PendingOffensiveAbility::default(),
        TalentBonuses::default(),
        BuffBonuses::default(),
        TemporaryBonuses::default(),
        AbilityCooldowns::default(),
    ));

    // Add authoritative physics separately so the spawn bundle
    // does not exceed Bevy's tuple Bundle limit.
    commands.entity(player_entity).insert((
        RigidBody::Dynamic,
        SleepingDisabled,
        Collider::capsule(0.5, 1.0),
        LinearVelocity::ZERO,
        ShapeCaster::new(
            Collider::sphere(0.4),
            Vec3::new(0.0, -1.0, 0.0),
            Quat::IDENTITY,
            Dir3::NEG_Y,
        )
        .with_max_distance(0.25)
        .with_max_hits(1),
        LockedAxes::new().lock_rotation_x().lock_rotation_z(),
    ));

    // Add networking components separately.
    commands.entity(player_entity).insert((
        Replicate::to_clients(NetworkTarget::All),
        InterpolationTarget::to_clients(NetworkTarget::All),
        ControlledBy {
            owner: connection_entity,
            lifetime: Default::default(),
        },
    ));

    info!(
        "SERVER: spawned player {player_entity:?} \
         for client {:?}, targetable_id={:?}, \
         connection={connection_entity:?}",
        remote_id.0, targetable_id,
    );
}

/// Applies authoritative player movement, rotation, and jumping.
pub(super) fn apply_player_input(
    mut players: Query<
        (
            &ActionState<PlayerInput>,
            &mut Rotation,
            &mut LinearVelocity,
            &ShapeHits,
            &PlayerOwner,
        ),
        With<Player>,
    >,
) {
    for (action_state, mut rotation, mut velocity, ground_hits, owner) in &mut players {
        let input = &action_state.0;

        let is_grounded = apply_player_movement(input, &mut rotation, &mut velocity, ground_hits);

        trace!(
            "SERVER PHYSICS: owner={:?}, \
             velocity={:?}, grounded={is_grounded}",
            owner.0, *velocity,
        );
    }
}

/// Copies the completed authoritative Bevy Transform into the
/// serializable component replicated to clients.
///
/// This remains separate from apply_player_input because Avian updates
/// Transform during the physics simulation.
pub(super) fn sync_network_transforms(
    mut combatants: Query<(&Transform, &mut NetworkTransform), With<Combatant>>,
) {
    for (transform, mut network_transform) in &mut combatants {
        network_transform.translation = transform.translation.to_array();

        network_transform.rotation = transform.rotation.to_array();
    }
}
