mod combat;
mod fireball;
mod spawn;

pub(crate) use spawn::spawn_initial_goblins;

pub(crate) use fireball::{
    FIREBALL_CAST_TICKS, FIREBALL_TRAVEL_TICKS, resolve_completed_fireballs, try_start_fireball,
};

pub(crate) use combat::choose_goblin_combat_action;
