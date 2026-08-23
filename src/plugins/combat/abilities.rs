//src/plugins/combat/abilities.rs
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Total angle considered the actor's front-facing combat arc.
///
/// 240 degrees means the remaining 120 degrees directly behind
/// the actor are considered its back.
pub const FRONT_COMBAT_ARC_DEGREES: f32 = 240.0;

/// Total angle considered directly behind an actor.
pub const BACK_COMBAT_ARC_DEGREES: f32 = 120.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbilityRecoveryPolicy {
    Offensive,
    BypassOffensiveRecovery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombatActionPolicy {
    ConsumesAction,
    DoesNotConsumeAction,
}

#[derive(Debug, Clone, Copy)]
pub struct ActiveAbilityRules {
    pub recovery_policy: AbilityRecoveryPolicy,
    pub action_policy: CombatActionPolicy,
}

/// Identifies a spellbook tab.
///
/// The system is intentionally capable of supporting eight tabs.
/// Only General exists right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Reflect)]
pub enum AbilityTab {
    General,
}

/// Distinguishes abilities that can be activated from passive
/// combat mechanics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Reflect)]
pub enum AbilityKind {
    Active,
    Passive,
}

/// Identifies a gameplay ability.
///
/// This is the authoritative ID used by server combat systems
/// and later by the client spellbook/action bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Reflect)]
pub enum AbilityId {
    Attack,
    Block,
    Dodge,
    Parry,
    Throw,

    Taunt,

    FireBow,
    Heal,
    IceBolt,
}

pub struct AbilityDefinition {
    pub id: AbilityId,
    pub tab: AbilityTab,
    pub kind: AbilityKind,

    pub name: &'static str,
    pub subtext: &'static str,
    pub description: &'static str,

    /// Execution rules exist only for active abilities.
    pub active_rules: Option<ActiveAbilityRules>,
}

impl AbilityId {
    pub fn definition(self) -> AbilityDefinition {
        match self {
            AbilityId::Attack => AbilityDefinition {
                id: self,
                tab: AbilityTab::General,
                kind: AbilityKind::Active,

                name: "Attack",
                subtext: "Attack every 2.4 seconds",
                description: "Automatically attacks the selected target while in melee range.",

                active_rules: Some(ActiveAbilityRules {
                    recovery_policy: AbilityRecoveryPolicy::BypassOffensiveRecovery,

                    action_policy: CombatActionPolicy::DoesNotConsumeAction,
                }),
            },

            AbilityId::Taunt => AbilityDefinition {
                id: self,
                tab: AbilityTab::General,
                kind: AbilityKind::Active,

                name: "Taunt",
                subtext: "Utility",
                description: "Forces the selected enemy to focus on you.",

                active_rules: Some(ActiveAbilityRules {
                    recovery_policy: AbilityRecoveryPolicy::BypassOffensiveRecovery,

                    action_policy: CombatActionPolicy::ConsumesAction,
                }),
            },

            AbilityId::Block => AbilityDefinition {
                id: self,
                tab: AbilityTab::General,
                kind: AbilityKind::Passive,

                name: "Block",
                subtext: "Requires shield",
                description: "Allows the character to block eligible physical attacks.",

                active_rules: None,
            },

            AbilityId::Dodge => AbilityDefinition {
                id: self,
                tab: AbilityTab::General,
                kind: AbilityKind::Passive,

                name: "Dodge",
                subtext: "",
                description: "Allows the character to dodge eligible attacks.",

                active_rules: None,
            },

            AbilityId::Parry => AbilityDefinition {
                id: self,
                tab: AbilityTab::General,
                kind: AbilityKind::Passive,

                name: "Parry",
                subtext: "Requires Melee Weapon",
                description: "Allows the character to parry eligible melee attacks.",

                active_rules: None,
            },

            AbilityId::Heal => AbilityDefinition {
                id: self,
                tab: AbilityTab::General,
                kind: AbilityKind::Active,
                name: "Heal",
                subtext: "",
                description: "",

                active_rules: Some(ActiveAbilityRules {
                    recovery_policy: AbilityRecoveryPolicy::BypassOffensiveRecovery,
                    action_policy: CombatActionPolicy::ConsumesAction,
                }),
            },

            AbilityId::Throw => AbilityDefinition {
                id: self,
                tab: AbilityTab::General,
                kind: AbilityKind::Active,
                name: "Throw",
                subtext: "8-30 yd range\nAttack speed 2.4 sec cooldown",
                description: "Fire held thrown weapon at the target.",

                active_rules: Some(ActiveAbilityRules {
                    recovery_policy: AbilityRecoveryPolicy::Offensive,
                    action_policy: CombatActionPolicy::ConsumesAction,
                }),
            },

            AbilityId::FireBow => AbilityDefinition {
                id: self,
                tab: AbilityTab::General,
                kind: AbilityKind::Active,
                name: "Fire Bow",
                subtext: "",
                description: "",

                active_rules: Some(ActiveAbilityRules {
                    recovery_policy: AbilityRecoveryPolicy::Offensive,
                    action_policy: CombatActionPolicy::ConsumesAction,
                }),
            },

            AbilityId::IceBolt => AbilityDefinition {
                id: self,
                tab: AbilityTab::General,
                kind: AbilityKind::Active,
                name: "Ice Bolt",
                subtext: "",
                description: "",

                active_rules: Some(ActiveAbilityRules {
                    recovery_policy: AbilityRecoveryPolicy::Offensive,
                    action_policy: CombatActionPolicy::ConsumesAction,
                }),
            },
        }
    }

    pub fn is_active(self) -> bool {
        self.definition().kind == AbilityKind::Active
    }

    pub fn is_passive(self) -> bool {
        self.definition().kind == AbilityKind::Passive
    }
}

pub const MELEE_RANGE: f32 = 2.5;

#[derive(Component, Debug, Default)]
pub struct MeleeState {
    /// Persistent auto-attack intent.
    pub armed: bool,
}

impl MeleeState {
    pub fn toggle(&mut self) {
        self.armed = !self.armed;
    }
}

/// Abilities available to a combatant.
///
/// Players and enemies share this component, but different actors
/// can receive different loadouts.
#[derive(Component, Serialize, Deserialize, Debug, Clone, Default, PartialEq, Reflect)]
pub struct AbilityLoadout {
    pub abilities: Vec<AbilityId>,
}

impl AbilityLoadout {
    pub fn new(abilities: impl IntoIterator<Item = AbilityId>) -> Self {
        Self {
            abilities: abilities.into_iter().collect(),
        }
    }

    pub fn has(&self, ability: AbilityId) -> bool {
        self.abilities.contains(&ability)
    }

    pub fn abilities_in_tab(&self, tab: AbilityTab) -> impl Iterator<Item = AbilityId> + '_ {
        self.abilities
            .iter()
            .copied()
            .filter(move |ability| ability.definition().tab == tab)
    }
}
