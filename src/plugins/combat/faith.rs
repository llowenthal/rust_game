use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub const DEFAULT_MAXIMUM_FAITH: u8 = 5;

/// Authoritative Templar Faith resource.
///
/// Faith is generated and spent by abilities. The server owns this
/// value and replicates it to clients for HUD presentation.
#[derive(Component, Serialize, Deserialize, Reflect, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Faith {
    pub current: u8,
    pub maximum: u8,
}

impl Default for Faith {
    fn default() -> Self {
        Self {
            current: 0,
            maximum: DEFAULT_MAXIMUM_FAITH,
        }
    }
}

impl Faith {
    pub fn new(maximum: u8) -> Self {
        Self {
            current: 0,
            maximum,
        }
    }

    /// Attempts to generate Faith.
    ///
    /// Returns the amount actually gained after respecting the cap.
    pub fn generate(&mut self, amount: u8) -> u8 {
        let previous = self.current;

        self.current = self.current.saturating_add(amount).min(self.maximum);

        self.current - previous
    }

    /// Returns whether the actor currently has enough Faith.
    pub fn can_spend(&self, amount: u8) -> bool {
        self.current >= amount
    }

    /// Attempts to spend Faith.
    ///
    /// Returns false without changing state if insufficient Faith
    /// is available.
    pub fn spend(&mut self, amount: u8) -> bool {
        if !self.can_spend(amount) {
            return false;
        }

        self.current -= amount;

        true
    }

    /// Clears the resource completely.
    pub fn clear(&mut self) {
        self.current = 0;
    }

    /// Returns current Faith as a normalized 0.0..=1.0 fraction.
    ///
    /// This will be useful for HUD rendering later.
    pub fn fraction(&self) -> f32 {
        if self.maximum == 0 {
            return 0.0;
        }

        self.current as f32 / self.maximum as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faith_starts_empty() {
        let faith = Faith::default();

        assert_eq!(faith.current, 0);
        assert_eq!(faith.maximum, 5);
    }

    #[test]
    fn faith_generation_respects_maximum() {
        let mut faith = Faith::default();

        assert_eq!(faith.generate(3), 3);
        assert_eq!(faith.current, 3);

        assert_eq!(faith.generate(4), 2);
        assert_eq!(faith.current, 5);
    }

    #[test]
    fn faith_spend_requires_enough_resource() {
        let mut faith = Faith::default();

        faith.generate(3);

        assert!(faith.spend(3));
        assert_eq!(faith.current, 0);

        assert!(!faith.spend(1));
        assert_eq!(faith.current, 0);
    }
}
