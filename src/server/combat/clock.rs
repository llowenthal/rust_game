use bevy::{ecs::schedule::ScheduleLabel, prelude::*};

pub const COMBAT_TICK_SECONDS: f32 = 0.6;

/// Monotonic authoritative combat tick.
///
/// One tick represents 0.6 seconds of game combat time.
#[derive(Resource, Debug, Default)]
pub(crate) struct CombatClock {
    pub tick: u64,
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum CombatPhase {
    Actions,
    Timers,
    Attacks,
    Effects,
    Cleanup,
}

/// Accumulates normal frame time until another combat tick is due.
///
/// This is intentionally separate from Bevy's normal FixedUpdate
/// schedule so movement and physics can remain smooth.
#[derive(Resource, Debug, Default)]
pub(crate) struct CombatTickAccumulator {
    elapsed: f32,
}

/// Dedicated schedule for server-authoritative combat.
///
/// Movement, physics, camera input, etc. do NOT run here.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct CombatTick;

/// Drives the 0.6-second combat schedule from normal server time.
///
/// If the server experiences a long frame, the while-loop catches
/// up any combat ticks that should have occurred rather than simply
/// discarding elapsed combat time.
pub(crate) fn drive_combat_ticks(world: &mut World) {
    let delta_seconds = world.resource::<Time>().delta_secs();

    {
        let mut accumulator = world.resource_mut::<CombatTickAccumulator>();

        accumulator.elapsed += delta_seconds;
    }

    loop {
        let should_tick = {
            let accumulator = world.resource::<CombatTickAccumulator>();

            accumulator.elapsed >= COMBAT_TICK_SECONDS
        };

        if !should_tick {
            break;
        }

        {
            let mut accumulator = world.resource_mut::<CombatTickAccumulator>();

            accumulator.elapsed -= COMBAT_TICK_SECONDS;
        }

        {
            let mut clock = world.resource_mut::<CombatClock>();

            clock.tick += 1;

            //info!("COMBAT TICK: {}", clock.tick);
        }

        world.run_schedule(CombatTick);
    }
}
