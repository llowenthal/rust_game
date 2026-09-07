//src/server/enemies/ai/mod.rs
mod components;
mod normal;

pub(crate) use components::{ForcedTarget, NormalEnemyAi};

pub(crate) use normal::{cleanup_expired_forced_targets, update_normal_enemy_ai};
