//src/server/enemies/mod.rs
pub(crate) mod ai;
pub(crate) mod common;
mod goblin;

pub(crate) use goblin::spawn_initial_goblins;
