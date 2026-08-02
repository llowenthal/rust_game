use bevy::prelude::*;

use crate::{
    plugins::{
        AbilityId, AbilityLoadout, Combatant, Health, MELEE_DAMAGE, MELEE_RANGE, MeleeState,
        apply_damage,
    },
    shared::{ActorProfile, CurrentTarget, TargetableId},
};

/// Counts down melee cooldowns.
///
/// Cooldown only exists after a successful hit.
/// Being armed while out of range does not start or reset it.
pub(crate) fn tick_melee_cooldowns(time: Res<Time>, mut combatants: Query<&mut MeleeState>) {
    let delta = time.delta_secs();

    for mut melee in &mut combatants {
        melee.tick_cooldown(delta);
    }
}

/// Resolves persistent melee auto-attacks.
///
/// An armed combatant attacks whenever:
///
/// - it possesses Melee
/// - its cooldown is ready
/// - it has a valid CurrentTarget
/// - that target is alive
/// - that target is within melee range
///
/// A successful hit starts the 2.4-second cooldown but does
/// NOT disarm the attacker.
pub(crate) fn resolve_melee_attacks(
    mut attackers: Query<
        (
            Entity,
            &ActorProfile,
            &Transform,
            &CurrentTarget,
            &AbilityLoadout,
            &mut MeleeState,
        ),
        With<Combatant>,
    >,

    mut targets: Query<
        (
            Entity,
            &TargetableId,
            &ActorProfile,
            &Transform,
            &mut Health,
        ),
        With<Combatant>,
    >,
) {
    for (
        attacker_entity,
        attacker_profile,
        attacker_transform,
        current_target,
        loadout,
        mut melee,
    ) in &mut attackers
    {
        if !melee.armed {
            continue;
        }

        if !melee.ready() {
            continue;
        }

        if !loadout.has(AbilityId::Melee) {
            continue;
        }

        let Some(target_id) = current_target.0 else {
            // Stay armed.
            // A target can be selected later.
            continue;
        };

        let Some((target_entity, _, target_profile, target_transform, mut target_health)) = targets
            .iter_mut()
            .find(|(_, id, _, _, _)| **id == target_id)
        else {
            // Target disappeared or is otherwise invalid.
            // Stay armed.
            continue;
        };

        // Melee should never damage the attacker itself.
        if target_entity == attacker_entity {
            continue;
        }

        if target_health.is_dead() {
            continue;
        }

        let distance = attacker_transform
            .translation
            .distance(target_transform.translation);

        if distance > MELEE_RANGE {
            // Important:
            // remain armed and do NOT start cooldown.
            continue;
        }

        // -------------------------------
        // Successful melee hit
        // -------------------------------

        apply_damage(&mut target_health, MELEE_DAMAGE);

        melee.start_cooldown();

        info!(
            "MELEE: '{}' hit '{}' for {:.0} damage \
             (health {:.0}/{:.0})",
            attacker_profile.display_name,
            target_profile.display_name,
            MELEE_DAMAGE,
            target_health.current,
            target_health.maximum,
        );
    }
}
