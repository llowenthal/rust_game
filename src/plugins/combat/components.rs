//src/plugins/combat/components
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Marks an entity as participating in the combat system.
///
/// Players, enemies, bosses, NPCs, and other combat-capable
/// entities should all have this marker.
#[derive(Component, Debug, Default)]
pub struct Combatant;

/// Authoritative health shared by all combatants.
#[derive(Component, Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Reflect)]
pub struct Health {
    pub current: f32,
    pub maximum: f32,
}

impl Health {
    pub fn new(maximum: f32) -> Self {
        Self {
            current: maximum,
            maximum,
        }
    }

    pub fn percentage(&self) -> f32 {
        if self.maximum <= 0.0 {
            return 0.0;
        }

        (self.current / self.maximum).clamp(0.0, 1.0)
    }

    pub fn is_dead(&self) -> bool {
        self.current <= 0.0
    }

    /// Applies damage and returns the amount of health actually removed.
    ///
    /// The returned value is effective damage, so overkill damage does
    /// not count beyond the target's remaining health.
    pub fn damage(&mut self, amount: f32) -> f32 {
        if !amount.is_finite() || amount <= 0.0 {
            return 0.0;
        }

        let previous = self.current;

        self.current = (self.current - amount).max(0.0);

        previous - self.current
    }

    pub fn heal(&mut self, amount: f32) {
        if !amount.is_finite() || amount <= 0.0 {
            return;
        }

        self.current = (self.current + amount).min(self.maximum);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_returns_effective_damage() {
        let mut health = Health::new(100.0);

        let dealt = health.damage(25.0);

        assert_eq!(dealt, 25.0);
        assert_eq!(health.current, 75.0);
    }

    #[test]
    fn overkill_damage_returns_only_health_removed() {
        let mut health = Health::new(100.0);
        health.current = 12.0;

        let dealt = health.damage(50.0);

        assert_eq!(dealt, 12.0);
        assert_eq!(health.current, 0.0);
        assert!(health.is_dead());
    }

    #[test]
    fn damage_to_dead_target_returns_zero() {
        let mut health = Health::new(100.0);
        health.current = 0.0;

        let dealt = health.damage(50.0);

        assert_eq!(dealt, 0.0);
        assert_eq!(health.current, 0.0);
    }

    #[test]
    fn invalid_damage_is_ignored() {
        let mut health = Health::new(100.0);

        assert_eq!(health.damage(0.0), 0.0);
        assert_eq!(health.damage(-10.0), 0.0);
        assert_eq!(health.damage(f32::NAN), 0.0);
        assert_eq!(health.damage(f32::INFINITY), 0.0);
        assert_eq!(health.damage(f32::NEG_INFINITY), 0.0);

        assert_eq!(health.current, 100.0);
    }

    #[test]
    fn invalid_healing_is_ignored() {
        let mut health = Health::new(100.0);
        health.current = 50.0;

        health.heal(-10.0);
        health.heal(f32::NAN);
        health.heal(f32::INFINITY);
        health.heal(f32::NEG_INFINITY);

        assert_eq!(health.current, 50.0);
    }
}
