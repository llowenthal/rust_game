use crate::{
    plugins::{CharacterStats, Health},
    shared::TargetableId,
};
use bevy::prelude::info;

use super::ThreatTable;

/// Result of applying authoritative combat damage.
///
/// Keeping the requested and effective amounts separate is important:
/// overkill damage must not generate additional threat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DamageResult {
    pub requested: f32,
    pub effective: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CombatDamageResult {
    pub damage: DamageResult,
    pub threat_generated: f32,
}

impl DamageResult {
    pub fn dealt_damage(self) -> bool {
        self.effective > 0.0
    }
}

/// Applies authoritative damage to a target.
///
/// This is the common health-mutation path for combat damage. It returns
/// effective damage so callers never need to derive it themselves.
///
/// This function intentionally knows nothing about threat or encounters.
pub(crate) fn apply_damage(target_health: &mut Health, amount: f32) -> DamageResult {
    let effective = target_health.damage(amount);

    DamageResult {
        requested: amount,
        effective,
    }
}

/// Generates damage-based threat for one hostile NPC.
///
/// Threat is based on effective damage rather than requested damage, so
/// overkill cannot inflate threat.
///
/// Encounter establishment is intentionally separate because a legitimate
/// attack attempt can establish combat even when it misses, is dodged,
/// parried, or blocked.
pub(crate) fn apply_damage_threat(
    threat: &mut ThreatTable,
    source: TargetableId,
    damage: DamageResult,
    threat_multiplier: f32,
) -> f32 {
    if !damage.effective.is_finite()
        || damage.effective <= 0.0
        || !threat_multiplier.is_finite()
        || threat_multiplier <= 0.0
    {
        return 0.0;
    }

    let generated = damage.effective * threat_multiplier;

    if !generated.is_finite() || generated <= 0.0 {
        return 0.0;
    }

    threat.add_threat(source, generated);

    generated
}

/// Applies authoritative combat damage and generates target-specific
/// damage threat when the target participates in the threat system.
///
/// A target without a ThreatTable still takes damage normally.
pub(crate) fn apply_combat_damage(
    target_health: &mut Health,
    target_threat: Option<&mut ThreatTable>,
    source: TargetableId,
    source_stats: Option<&CharacterStats>,
    amount: f32,
    ability_threat_multiplier: f32,
) -> CombatDamageResult {
    let damage = apply_damage(target_health, amount);

    let character_threat_multiplier = source_stats
        .map(|stats| 1.0 + stats.secondary.threat_modifier)
        .unwrap_or(1.0)
        .max(0.0);

    let total_threat_multiplier = ability_threat_multiplier * character_threat_multiplier;

    let threat_generated = match target_threat {
        Some(threat) => {
            let generated = apply_damage_threat(threat, source, damage, total_threat_multiplier);

            info!(
                "DAMAGE THREAT: source={:?} effective_damage={:.1} \
             ability_multiplier={:.2} character_multiplier={:.2} \
             total_multiplier={:.2} generated={:.1} total_threat={:.1}",
                source,
                damage.effective,
                ability_threat_multiplier,
                character_threat_multiplier,
                total_threat_multiplier,
                generated,
                threat.threat_for(source),
            );

            generated
        }
        None => 0.0,
    };

    CombatDamageResult {
        damage,
        threat_generated,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_result_reports_effective_damage() {
        let mut health = Health::new(100.0);

        let result = apply_damage(&mut health, 25.0);

        assert_eq!(result.requested, 25.0);
        assert_eq!(result.effective, 25.0);
        assert_eq!(health.current, 75.0);
        assert!(result.dealt_damage());
    }

    #[test]
    fn overkill_only_reports_remaining_health() {
        let mut health = Health::new(10.0);

        let result = apply_damage(&mut health, 50.0);

        assert_eq!(result.requested, 50.0);
        assert_eq!(result.effective, 10.0);
        assert_eq!(health.current, 0.0);
    }

    #[test]
    fn dead_target_produces_no_effective_damage() {
        let mut health = Health::new(100.0);
        health.damage(100.0);

        let result = apply_damage(&mut health, 25.0);

        assert_eq!(result.effective, 0.0);
        assert!(!result.dealt_damage());
    }

    #[test]
    fn damage_threat_uses_effective_damage() {
        let source = TargetableId(1);
        let mut health = Health::new(10.0);
        let mut threat = ThreatTable::default();

        let damage = apply_damage(&mut health, 50.0);
        let generated = apply_damage_threat(&mut threat, source, damage, 1.0);

        assert_eq!(generated, 10.0);
        assert_eq!(threat.threat_for(source), 10.0);
    }

    #[test]
    fn damage_threat_applies_multiplier() {
        let source = TargetableId(1);
        let mut health = Health::new(100.0);
        let mut threat = ThreatTable::default();

        let damage = apply_damage(&mut health, 20.0);
        let generated = apply_damage_threat(&mut threat, source, damage, 1.5);

        assert_eq!(generated, 30.0);
        assert_eq!(threat.threat_for(source), 30.0);
    }

    #[test]
    fn zero_multiplier_generates_no_threat() {
        let source = TargetableId(1);
        let mut health = Health::new(100.0);
        let mut threat = ThreatTable::default();

        let damage = apply_damage(&mut health, 20.0);
        let generated = apply_damage_threat(&mut threat, source, damage, 0.0);

        assert_eq!(generated, 0.0);
        assert_eq!(threat.threat_for(source), 0.0);
    }

    #[test]
    fn combat_damage_generates_threat_when_target_has_threat_table() {
        let source = TargetableId(1);
        let mut health = Health::new(100.0);
        let mut threat = ThreatTable::default();

        let result = apply_combat_damage(&mut health, Some(&mut threat), source, None, 20.0, 1.0);

        assert_eq!(result.damage.effective, 20.0);
        assert_eq!(result.threat_generated, 20.0);
        assert_eq!(health.current, 80.0);
        assert_eq!(threat.threat_for(source), 20.0);
    }

    #[test]
    fn combat_damage_without_threat_table_still_deals_damage() {
        let source = TargetableId(1);
        let mut health = Health::new(100.0);

        let result = apply_combat_damage(&mut health, Some(&mut threat), source, None, 20.0, 1.0);

        assert_eq!(result.damage.effective, 20.0);
        assert_eq!(result.threat_generated, 0.0);
        assert_eq!(health.current, 80.0);
    }

    #[test]
    fn combat_damage_uses_effective_damage_for_threat() {
        let source = TargetableId(1);
        let mut health = Health::new(5.0);
        let mut threat = ThreatTable::default();

        let result = apply_combat_damage(&mut health, Some(&mut threat), source, None, 50.0, 1.0);

        assert_eq!(result.damage.effective, 5.0);
        assert_eq!(result.threat_generated, 5.0);
        assert_eq!(threat.threat_for(source), 5.0);
    }

    #[test]
    fn combat_damage_combines_character_and_ability_threat_modifiers() {
        let source = TargetableId(1);
        let mut health = Health::new(100.0);
        let mut threat = ThreatTable::default();

        let mut stats = CharacterStats::default();
        stats.secondary.threat_modifier = 0.20;

        let result = apply_combat_damage(
            &mut health,
            Some(&mut threat),
            source,
            Some(&stats),
            20.0,
            1.5,
        );

        // 20 damage × 1.5 ability threat × 1.2 character threat
        assert_eq!(result.damage.effective, 20.0);
        assert_eq!(result.threat_generated, 36.0);
        assert_eq!(threat.threat_for(source), 36.0);
    }
}
