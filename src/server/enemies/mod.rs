//src/server/enemies/mod.rs
pub(crate) mod ai;
pub(crate) mod common;
mod goblin;

pub(crate) use goblin::{
    choose_goblin_combat_action, resolve_completed_fireballs, spawn_initial_goblins,
};
