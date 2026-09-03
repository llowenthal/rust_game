//src/server/enemies/ai/mod.rs
mod components;
mod normal;

pub(crate) use components::NormalEnemyAi;

pub(crate) use normal::update_normal_enemy_ai;
