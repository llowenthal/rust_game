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

#[derive(Debug, Clone, Copy, Default)]
pub struct FaithRules {
    pub cost: u8,
    pub generation: u8,
}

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

    /// Number of combat ticks before this ability can be activated again.
    ///
    /// A value of 0 means the ability has no individual cooldown.
    pub cooldown_ticks: u64,
}

/// Identifies a spellbook tab.
///
/// General contains abilities that are not tied to a specific class.
/// Class-specific abilities live in that class's spellbook tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Reflect)]
pub enum AbilityTab {
    General,
    Templar,
    Theurgist,
    Cleric,
    Inquisitor,
    Prophet,
    Exorcist,
    Pilgrim,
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
    /// Persistent auto-attack.
    ///
    /// The equipped main-hand weapon determines whether the
    /// attack uses melee, ranged, or magic combat rules.
    AutoAttack,

    /// Templar melee Faith generator.
    RighteousStrike,

    /// Templar melee Faith spender.
    Smite,

    /// Utility ability.
    Challenge,

    /// Utility interrupt ability.
    Rebuke,

    /// Passive chance/capability to block.
    Block,

    /// Passive chance/capability to dodge.
    Dodge,

    /// Passive chance/capability to parry.
    Parry,

    /// Healing spell.
    Heal,

    /// Offensive spell.
    IceBolt,

    /// Enemy magical projectile attack.
    Fireball,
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

    /// Faith generated or spent when this ability successfully
    /// reaches its resource-triggering execution point.
    pub faith: FaithRules,
}

impl AbilityId {
    pub fn definition(self) -> AbilityDefinition {
        match self {
            AbilityId::AutoAttack => AbilityDefinition {
                id: self,
                tab: AbilityTab::General,
                kind: AbilityKind::Active,

                name: "Auto Attack",
                subtext: "",
                description: "Automatically attacks the selected target using the equipped main-hand weapon.",

                active_rules: Some(ActiveAbilityRules {
                    recovery_policy: AbilityRecoveryPolicy::BypassOffensiveRecovery,
                    action_policy: CombatActionPolicy::DoesNotConsumeAction,
                    cooldown_ticks: 0,
                }),
                faith: FaithRules::default(),
            },

            AbilityId::RighteousStrike => AbilityDefinition {
                id: self,
                tab: AbilityTab::Templar,
                kind: AbilityKind::Active,

                name: "Righteous Strike",
                subtext: "Faith Generator",
                description: "Strike the target with your melee weapon and generate 1 Faith.",

                active_rules: Some(ActiveAbilityRules {
                    recovery_policy: AbilityRecoveryPolicy::Offensive,
                    action_policy: CombatActionPolicy::ConsumesAction,
                    cooldown_ticks: 0,
                }),

                faith: FaithRules {
                    cost: 0,
                    generation: 1,
                },
            },

            AbilityId::Smite => AbilityDefinition {
                id: self,
                tab: AbilityTab::Templar,
                kind: AbilityKind::Active,

                name: "Smite",
                subtext: "Costs 3 Faith",
                description: "Smite the target with a powerful melee attack.",

                active_rules: Some(ActiveAbilityRules {
                    recovery_policy: AbilityRecoveryPolicy::Offensive,
                    action_policy: CombatActionPolicy::ConsumesAction,
                    cooldown_ticks: 0,
                }),

                faith: FaithRules {
                    cost: 3,
                    generation: 0,
                },
            },

            AbilityId::Challenge => AbilityDefinition {
                id: self,
                tab: AbilityTab::Templar,
                kind: AbilityKind::Active,

                name: "Challenge",
                subtext: "Utility",
                description: "Forces the selected enemy to focus on you.",

                active_rules: Some(ActiveAbilityRules {
                    recovery_policy: AbilityRecoveryPolicy::BypassOffensiveRecovery,
                    action_policy: CombatActionPolicy::ConsumesAction,
                    cooldown_ticks: 50,
                }),
                faith: FaithRules::default(),
            },

            AbilityId::Rebuke => AbilityDefinition {
                id: self,
                tab: AbilityTab::Templar,
                kind: AbilityKind::Active,

                name: "Rebuke",
                subtext: "Interrupt",
                description: "Interrupt the selected enemy's current interruptible ability.",

                active_rules: Some(ActiveAbilityRules {
                    recovery_policy: AbilityRecoveryPolicy::BypassOffensiveRecovery,
                    action_policy: CombatActionPolicy::ConsumesAction,
                    cooldown_ticks: 25,
                }),

                faith: FaithRules::default(),
            },

            AbilityId::Block => AbilityDefinition {
                id: self,
                tab: AbilityTab::General,
                kind: AbilityKind::Passive,

                name: "Block",
                subtext: "Requires shield",
                description: "Allows the character to block eligible physical attacks.",

                active_rules: None,
                faith: FaithRules::default(),
            },

            AbilityId::Dodge => AbilityDefinition {
                id: self,
                tab: AbilityTab::General,
                kind: AbilityKind::Passive,

                name: "Dodge",
                subtext: "",
                description: "Allows the character to dodge eligible attacks.",

                active_rules: None,
                faith: FaithRules::default(),
            },

            AbilityId::Parry => AbilityDefinition {
                id: self,
                tab: AbilityTab::General,
                kind: AbilityKind::Passive,

                name: "Parry",
                subtext: "Requires Melee Weapon",
                description: "Allows the character to parry eligible melee attacks.",

                active_rules: None,
                faith: FaithRules::default(),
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
                    cooldown_ticks: 0,
                }),
                faith: FaithRules::default(),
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
                    cooldown_ticks: 0,
                }),
                faith: FaithRules::default(),
            },

            AbilityId::Fireball => AbilityDefinition {
                id: self,
                tab: AbilityTab::General,
                kind: AbilityKind::Active,

                name: "Fireball",
                subtext: "4-tick cast",
                description: "Launches a magical attack at all players on the caster's threat table.",

                active_rules: Some(ActiveAbilityRules {
                    recovery_policy: AbilityRecoveryPolicy::BypassOffensiveRecovery,
                    action_policy: CombatActionPolicy::ConsumesAction,
                    cooldown_ticks: 2,
                }),

                faith: FaithRules::default(),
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
pub struct AutoAttackState {
    pub enabled: bool,
}

impl AutoAttackState {
    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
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
