use bevy::prelude::*;

use crate::{
    plugins::AbilityId,
    server::combat::{AbilityCooldowns, ActiveCast, CombatClock, CompletedCast},
};

pub(crate) const FIREBALL_CAST_TICKS: u64 = 4;
pub(crate) const FIREBALL_TRAVEL_TICKS: u64 = 1;

/// Attempts to begin an interruptible Fireball cast.
///
/// Returns true if the cast was successfully started.
pub(crate) fn try_start_fireball(
    commands: &mut Commands,
    entity: Entity,
    clock: &CombatClock,
    cooldowns: &AbilityCooldowns,
) -> bool {
    if !cooldowns.is_ready(AbilityId::Fireball, clock.tick) {
        return false;
    }

    commands.entity(entity).insert(ActiveCast::new(
        AbilityId::Fireball,
        clock.tick,
        FIREBALL_CAST_TICKS,
        true,
    ));

    info!(
        "FIREBALL: cast started on tick {}, completes on tick {}",
        clock.tick,
        clock.tick.saturating_add(FIREBALL_CAST_TICKS),
    );

    true
}

/// Resolves a successfully completed Fireball cast.
///
/// For now this starts Fireball's normal cooldown and consumes the
/// CompletedCast marker. Projectile creation and damage will be added next.
pub(crate) fn resolve_completed_fireballs(
    mut commands: Commands,
    clock: Res<CombatClock>,
    mut casts: Query<(Entity, &CompletedCast, &mut AbilityCooldowns)>,
) {
    for (entity, completed_cast, mut cooldowns) in &mut casts {
        if completed_cast.ability != AbilityId::Fireball {
            continue;
        }

        let definition = AbilityId::Fireball.definition();

        let Some(rules) = definition.active_rules else {
            warn!("FIREBALL: completed cast has no active ability rules");
            commands.entity(entity).remove::<CompletedCast>();
            continue;
        };

        cooldowns.start(AbilityId::Fireball, clock.tick, rules.cooldown_ticks);

        info!(
            "FIREBALL: resolved on tick {}, cooldown={} ticks, ready_tick={}",
            clock.tick,
            rules.cooldown_ticks,
            clock.tick.saturating_add(rules.cooldown_ticks),
        );

        commands.entity(entity).remove::<CompletedCast>();
    }
}
