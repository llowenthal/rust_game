//src/server/combat/threat.rs
use std::collections::HashMap;

use bevy::prelude::*;

use crate::shared::TargetableId;

pub const INITIAL_AGGRO_THREAT: f32 = 1.0;

pub const THREAT_TARGET_SWITCH_RATIO: f32 = 1.10;

/// Authoritative per-NPC threat table.
///
/// Each hostile NPC owns its own table. Threat is tracked against
/// stable gameplay identities rather than Bevy Entity values.
#[derive(Component, Debug, Clone, Default)]
pub struct ThreatTable {
    entries: HashMap<TargetableId, f32>,
}

impl ThreatTable {
    /// Returns the current threat value for a target.
    pub fn threat_for(&self, target: TargetableId) -> f32 {
        self.entries.get(&target).copied().unwrap_or(0.0)
    }

    /// Adds threat toward a target.
    ///
    /// Non-positive values are ignored.
    pub fn add_threat(&mut self, target: TargetableId, amount: f32) {
        if !amount.is_finite() || amount <= 0.0 {
            return;
        }

        *self.entries.entry(target).or_insert(0.0) += amount;
    }

    /// Ensures this NPC has an initial aggro entry for the target.
    ///
    /// This does not overwrite threat that has already been generated.
    pub fn add_initial_aggro(&mut self, target: TargetableId) {
        self.entries.entry(target).or_insert(INITIAL_AGGRO_THREAT);
    }

    /// Removes a target entirely from this NPC's threat table.
    pub fn remove(&mut self, target: TargetableId) {
        self.entries.remove(&target);
    }

    /// Removes all threat entries.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns the highest-threat target currently in the table.
    pub fn highest_threat_target(&self) -> Option<(TargetableId, f32)> {
        self.entries
            .iter()
            .max_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(&target, &threat)| (target, threat))
    }

    /// Determines whether a candidate has enough threat to pull
    /// aggro from the NPC's current target.
    pub fn should_switch_target(&self, current: TargetableId, candidate: TargetableId) -> bool {
        if current == candidate {
            return false;
        }

        let current_threat = self.threat_for(current);
        let candidate_threat = self.threat_for(candidate);

        if candidate_threat <= 0.0 {
            return false;
        }

        if current_threat <= 0.0 {
            return true;
        }

        candidate_threat >= current_threat * THREAT_TARGET_SWITCH_RATIO
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threat_defaults_to_zero() {
        let table = ThreatTable::default();

        assert_eq!(table.threat_for(TargetableId(1)), 0.0);
    }

    #[test]
    fn threat_accumulates_per_target() {
        let mut table = ThreatTable::default();

        table.add_threat(TargetableId(1), 10.0);
        table.add_threat(TargetableId(1), 5.0);
        table.add_threat(TargetableId(2), 7.0);

        assert_eq!(table.threat_for(TargetableId(1)), 15.0);
        assert_eq!(table.threat_for(TargetableId(2)), 7.0);
    }

    #[test]
    fn initial_aggro_does_not_overwrite_existing_threat() {
        let mut table = ThreatTable::default();

        table.add_threat(TargetableId(1), 25.0);
        table.add_initial_aggro(TargetableId(1));

        assert_eq!(table.threat_for(TargetableId(1)), 25.0);
    }

    #[test]
    fn highest_threat_target_is_returned() {
        let mut table = ThreatTable::default();

        table.add_threat(TargetableId(1), 10.0);
        table.add_threat(TargetableId(2), 30.0);
        table.add_threat(TargetableId(3), 20.0);

        assert_eq!(table.highest_threat_target(), Some((TargetableId(2), 30.0)));
    }

    #[test]
    fn target_switch_requires_ten_percent_more_threat() {
        let mut table = ThreatTable::default();

        let current = TargetableId(1);
        let candidate = TargetableId(2);

        table.add_threat(current, 100.0);
        table.add_threat(candidate, 109.0);

        assert!(!table.should_switch_target(current, candidate));

        table.add_threat(candidate, 1.0);

        assert!(table.should_switch_target(current, candidate));
    }

    #[test]
    fn invalid_threat_values_are_ignored() {
        let mut table = ThreatTable::default();
        let target = TargetableId(1);

        table.add_threat(target, -10.0);
        table.add_threat(target, 0.0);
        table.add_threat(target, f32::NAN);
        table.add_threat(target, f32::INFINITY);
        table.add_threat(target, f32::NEG_INFINITY);

        assert_eq!(table.threat_for(target), 0.0);
        assert!(table.is_empty());
    }
}
