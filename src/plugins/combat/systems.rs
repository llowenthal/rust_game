use super::components::Health;

/// Applies authoritative damage to a combatant.
///
/// All damage eventually passes through this function,
/// whether it comes from:
///
/// - melee
/// - arrows
/// - spells
/// - enemy attacks
/// - environmental effects
pub fn apply_damage(health: &mut Health, amount: f32) {
    health.damage(amount);
}

/// Applies authoritative healing.
pub fn apply_healing(health: &mut Health, amount: f32) {
    health.heal(amount);
}
