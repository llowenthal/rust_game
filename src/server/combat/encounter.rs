//src/server/combat/encounter.rs
use std::collections::{HashMap, HashSet};

use bevy::prelude::*;

use crate::shared::TargetableId;

/// Number of combat ticks an encounter remains active after its
/// last hostile NPC leaves.
///
/// At 0.6 seconds per combat tick, three ticks is 1.8 seconds.
pub const COMBAT_EXIT_DELAY_TICKS: u64 = 3;

/// Stable server-side identifier for a combat encounter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EncounterId(pub u64);

/// Result of attempting to place a player and hostile NPC
/// into the same combat encounter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncounterJoinResult {
    /// Neither actor was in combat, so a new encounter was created.
    Created(EncounterId),

    /// One actor was already in combat and the other joined that encounter.
    Joined(EncounterId),

    /// Both actors were already members of the same encounter.
    AlreadyTogether(EncounterId),

    /// Both actors belong to different active encounters.
    ///
    /// Encounter merging will be handled explicitly rather than
    /// silently moving actors between encounters.
    DifferentEncounters {
        player_encounter: EncounterId,
        hostile_encounter: EncounterId,
    },
}

/// Authoritative registry of active combat encounters.
///
/// This provides fast lookup from any participating actor to the
/// encounter it currently belongs to. An actor may belong to at
/// most one combat encounter at a time.
#[derive(Resource, Debug, Default)]
pub struct CombatEncounterRegistry {
    next_id: u64,
    encounters: HashMap<EncounterId, CombatEncounter>,
    memberships: HashMap<TargetableId, EncounterId>,
}

impl CombatEncounterRegistry {
    /// Creates a new empty combat encounter.
    pub fn create_encounter(&mut self) -> EncounterId {
        let id = EncounterId(self.next_id);
        self.next_id += 1;

        self.encounters.insert(id, CombatEncounter::default());

        id
    }

    /// Returns the encounter containing this actor.
    pub fn encounter_for(&self, actor: TargetableId) -> Option<EncounterId> {
        self.memberships.get(&actor).copied()
    }

    pub fn encounter(&self, id: EncounterId) -> Option<&CombatEncounter> {
        self.encounters.get(&id)
    }

    pub fn encounter_mut(&mut self, id: EncounterId) -> Option<&mut CombatEncounter> {
        self.encounters.get_mut(&id)
    }

    /// Adds a player to an encounter.
    ///
    /// Returns false if the actor already belongs to a different
    /// encounter or if the requested encounter does not exist.
    pub fn add_player(&mut self, encounter_id: EncounterId, player: TargetableId) -> bool {
        if let Some(existing) = self.encounter_for(player) {
            return existing == encounter_id;
        }

        let Some(encounter) = self.encounters.get_mut(&encounter_id) else {
            return false;
        };

        encounter.add_player(player);
        self.memberships.insert(player, encounter_id);

        true
    }

    /// Adds a hostile NPC to an encounter.
    ///
    /// Returns false if the actor already belongs to a different
    /// encounter or if the requested encounter does not exist.
    pub fn add_hostile(&mut self, encounter_id: EncounterId, hostile: TargetableId) -> bool {
        if let Some(existing) = self.encounter_for(hostile) {
            return existing == encounter_id;
        }

        let Some(encounter) = self.encounters.get_mut(&encounter_id) else {
            return false;
        };

        encounter.add_hostile(hostile);
        self.memberships.insert(hostile, encounter_id);

        true
    }

    /// Places a player and hostile NPC into the same combat encounter.
    ///
    /// This handles the four possible membership states without silently
    /// moving an actor out of an existing encounter.
    pub fn join_player_and_hostile(
        &mut self,
        player: TargetableId,
        hostile: TargetableId,
    ) -> EncounterJoinResult {
        let player_encounter = self.encounter_for(player);
        let hostile_encounter = self.encounter_for(hostile);

        match (player_encounter, hostile_encounter) {
            (None, None) => {
                let encounter_id = self.create_encounter();

                self.add_player(encounter_id, player);
                self.add_hostile(encounter_id, hostile);

                EncounterJoinResult::Created(encounter_id)
            }

            (Some(encounter_id), None) => {
                self.add_hostile(encounter_id, hostile);

                EncounterJoinResult::Joined(encounter_id)
            }

            (None, Some(encounter_id)) => {
                self.add_player(encounter_id, player);

                EncounterJoinResult::Joined(encounter_id)
            }

            (Some(player_encounter), Some(hostile_encounter))
                if player_encounter == hostile_encounter =>
            {
                EncounterJoinResult::AlreadyTogether(player_encounter)
            }

            (Some(player_encounter), Some(hostile_encounter)) => {
                EncounterJoinResult::DifferentEncounters {
                    player_encounter,
                    hostile_encounter,
                }
            }
        }
    }

    /// Removes a player from its current encounter.
    ///
    /// Returns the encounter the player was removed from.
    pub fn remove_player(&mut self, player: TargetableId) -> Option<EncounterId> {
        let encounter_id = self.memberships.remove(&player)?;

        if let Some(encounter) = self.encounters.get_mut(&encounter_id) {
            encounter.remove_player(player);
        }

        Some(encounter_id)
    }

    /// Removes a hostile NPC from its current encounter.
    ///
    /// If this was the final active hostile, the encounter begins its
    /// three-combat-tick exit countdown.
    ///
    /// Returns the encounter the hostile was removed from.
    pub fn remove_hostile(
        &mut self,
        hostile: TargetableId,
        current_tick: u64,
    ) -> Option<EncounterId> {
        let encounter_id = self.memberships.remove(&hostile)?;

        if let Some(encounter) = self.encounters.get_mut(&encounter_id) {
            encounter.remove_hostile(hostile, current_tick);
        }

        Some(encounter_id)
    }

    /// Removes encounters whose combat-exit countdown has completed.
    ///
    /// Player memberships are removed at the same time, making those
    /// players officially out of combat.
    pub fn cleanup_finished_encounters(&mut self, current_tick: u64) -> Vec<EncounterId> {
        let finished: Vec<EncounterId> = self
            .encounters
            .iter()
            .filter_map(|(&id, encounter)| encounter.is_ready_to_end(current_tick).then_some(id))
            .collect();

        for encounter_id in &finished {
            let Some(encounter) = self.encounters.remove(encounter_id) else {
                continue;
            };

            for player in encounter.players {
                self.memberships.remove(&player);
            }

            for hostile in encounter.hostiles {
                self.memberships.remove(&hostile);
            }
        }

        finished
    }
}

/// Authoritative state for one active combat encounter.
///
/// The encounter determines which players and hostile NPCs belong
/// to the same fight. Individual NPC threat remains stored separately
/// in each NPC's ThreatTable.
#[derive(Debug)]
pub struct CombatEncounter {
    pub players: HashSet<TargetableId>,
    pub hostiles: HashSet<TargetableId>,

    /// Combat tick when the encounter may end.
    ///
    /// None means the encounter currently has active hostiles.
    pub exit_tick: Option<u64>,
}

impl Default for CombatEncounter {
    fn default() -> Self {
        Self {
            players: HashSet::new(),
            hostiles: HashSet::new(),
            exit_tick: None,
        }
    }
}

impl CombatEncounter {
    pub fn add_player(&mut self, player: TargetableId) {
        self.players.insert(player);
    }

    /// Adds a hostile to the encounter.
    ///
    /// Any pending combat exit is cancelled because the encounter
    /// once again contains an active hostile.
    pub fn add_hostile(&mut self, hostile: TargetableId) {
        self.hostiles.insert(hostile);
        self.exit_tick = None;
    }

    pub fn remove_player(&mut self, player: TargetableId) {
        self.players.remove(&player);
    }

    /// Removes a hostile from the encounter.
    ///
    /// When the final hostile leaves, the three-tick combat-exit
    /// countdown begins.
    pub fn remove_hostile(&mut self, hostile: TargetableId, current_tick: u64) {
        self.hostiles.remove(&hostile);

        if self.hostiles.is_empty() && self.exit_tick.is_none() {
            self.exit_tick = Some(current_tick + COMBAT_EXIT_DELAY_TICKS);
        }
    }

    pub fn has_active_hostiles(&self) -> bool {
        !self.hostiles.is_empty()
    }

    pub fn hostiles(&self) -> impl Iterator<Item = TargetableId> + '_ {
        self.hostiles.iter().copied()
    }

    pub fn players(&self) -> impl Iterator<Item = TargetableId> + '_ {
        self.players.iter().copied()
    }

    pub fn is_ready_to_end(&self, current_tick: u64) -> bool {
        self.hostiles.is_empty()
            && self
                .exit_tick
                .is_some_and(|exit_tick| current_tick >= exit_tick)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encounter_starts_without_exit_countdown() {
        let encounter = CombatEncounter::default();

        assert!(encounter.exit_tick.is_none());
    }

    #[test]
    fn removing_last_hostile_starts_three_tick_exit_delay() {
        let mut encounter = CombatEncounter::default();

        encounter.add_hostile(TargetableId(100));
        encounter.remove_hostile(TargetableId(100), 50);

        assert_eq!(encounter.exit_tick, Some(53));
        assert!(!encounter.is_ready_to_end(52));
        assert!(encounter.is_ready_to_end(53));
    }

    #[test]
    fn removing_one_of_multiple_hostiles_does_not_start_exit_delay() {
        let mut encounter = CombatEncounter::default();

        encounter.add_hostile(TargetableId(100));
        encounter.add_hostile(TargetableId(101));

        encounter.remove_hostile(TargetableId(100), 50);

        assert!(encounter.has_active_hostiles());
        assert!(encounter.exit_tick.is_none());
    }

    #[test]
    fn new_hostile_cancels_pending_exit() {
        let mut encounter = CombatEncounter::default();

        encounter.add_hostile(TargetableId(100));
        encounter.remove_hostile(TargetableId(100), 50);

        assert_eq!(encounter.exit_tick, Some(53));

        encounter.add_hostile(TargetableId(101));

        assert!(encounter.has_active_hostiles());
        assert!(encounter.exit_tick.is_none());
        assert!(!encounter.is_ready_to_end(53));
    }

    #[test]
    fn players_are_tracked_independently_from_hostiles() {
        let mut encounter = CombatEncounter::default();

        encounter.add_player(TargetableId(1));
        encounter.add_player(TargetableId(2));
        encounter.add_hostile(TargetableId(100));

        assert!(encounter.players.contains(&TargetableId(1)));
        assert!(encounter.players.contains(&TargetableId(2)));
        assert!(encounter.hostiles.contains(&TargetableId(100)));
    }

    #[test]
    fn registry_creates_unique_encounters() {
        let mut registry = CombatEncounterRegistry::default();

        let first = registry.create_encounter();
        let second = registry.create_encounter();

        assert_ne!(first, second);
    }

    #[test]
    fn registry_tracks_player_membership() {
        let mut registry = CombatEncounterRegistry::default();

        let encounter = registry.create_encounter();
        let player = TargetableId(1);

        assert!(registry.add_player(encounter, player));

        assert_eq!(registry.encounter_for(player), Some(encounter));
    }

    #[test]
    fn registry_tracks_hostile_membership() {
        let mut registry = CombatEncounterRegistry::default();

        let encounter = registry.create_encounter();
        let hostile = TargetableId(100);

        assert!(registry.add_hostile(encounter, hostile));

        assert_eq!(registry.encounter_for(hostile), Some(encounter));
    }

    #[test]
    fn actor_cannot_join_two_encounters() {
        let mut registry = CombatEncounterRegistry::default();

        let first = registry.create_encounter();
        let second = registry.create_encounter();

        let player = TargetableId(1);

        assert!(registry.add_player(first, player));
        assert!(!registry.add_player(second, player));

        assert_eq!(registry.encounter_for(player), Some(first));
    }

    #[test]
    fn removing_player_clears_player_membership() {
        let mut registry = CombatEncounterRegistry::default();

        let encounter = registry.create_encounter();
        let player = TargetableId(1);

        registry.add_player(encounter, player);

        assert_eq!(registry.remove_player(player), Some(encounter));
        assert_eq!(registry.encounter_for(player), None);
    }

    #[test]
    fn removing_last_hostile_keeps_players_in_combat_during_exit_delay() {
        let mut registry = CombatEncounterRegistry::default();

        let encounter = registry.create_encounter();

        let player = TargetableId(1);
        let hostile = TargetableId(100);

        registry.add_player(encounter, player);
        registry.add_hostile(encounter, hostile);

        registry.remove_hostile(hostile, 50);

        assert_eq!(registry.encounter_for(hostile), None);

        // Player remains in combat during ticks 50, 51, and 52.
        assert_eq!(registry.encounter_for(player), Some(encounter));

        registry.cleanup_finished_encounters(52);

        assert_eq!(registry.encounter_for(player), Some(encounter));
    }

    #[test]
    fn finished_encounter_removes_player_memberships() {
        let mut registry = CombatEncounterRegistry::default();

        let encounter = registry.create_encounter();

        let player_one = TargetableId(1);
        let player_two = TargetableId(2);
        let hostile = TargetableId(100);

        registry.add_player(encounter, player_one);
        registry.add_player(encounter, player_two);
        registry.add_hostile(encounter, hostile);

        registry.remove_hostile(hostile, 50);

        let finished = registry.cleanup_finished_encounters(53);

        assert_eq!(finished, vec![encounter]);

        assert_eq!(registry.encounter_for(player_one), None);
        assert_eq!(registry.encounter_for(player_two), None);

        assert!(registry.encounter(encounter).is_none());
    }

    #[test]
    fn new_hostile_during_exit_delay_preserves_encounter() {
        let mut registry = CombatEncounterRegistry::default();

        let encounter = registry.create_encounter();

        let player = TargetableId(1);
        let first_hostile = TargetableId(100);
        let second_hostile = TargetableId(101);

        registry.add_player(encounter, player);
        registry.add_hostile(encounter, first_hostile);

        registry.remove_hostile(first_hostile, 50);

        // A patrol joins before the encounter resolves.
        assert!(registry.add_hostile(encounter, second_hostile));

        let finished = registry.cleanup_finished_encounters(53);

        assert!(finished.is_empty());
        assert_eq!(registry.encounter_for(player), Some(encounter));
        assert_eq!(registry.encounter_for(second_hostile), Some(encounter));

        let encounter = registry.encounter(encounter).unwrap();

        assert!(encounter.exit_tick.is_none());
        assert!(encounter.has_active_hostiles());
    }

    #[test]
    fn joining_unengaged_player_and_hostile_creates_encounter() {
        let mut registry = CombatEncounterRegistry::default();

        let player = TargetableId(1);
        let hostile = TargetableId(100);

        let result = registry.join_player_and_hostile(player, hostile);

        let EncounterJoinResult::Created(encounter_id) = result else {
            panic!("expected a new encounter");
        };

        assert_eq!(registry.encounter_for(player), Some(encounter_id));
        assert_eq!(registry.encounter_for(hostile), Some(encounter_id));
    }

    #[test]
    fn new_hostile_joins_players_existing_encounter() {
        let mut registry = CombatEncounterRegistry::default();

        let player = TargetableId(1);
        let first_hostile = TargetableId(100);
        let second_hostile = TargetableId(101);

        let EncounterJoinResult::Created(encounter_id) =
            registry.join_player_and_hostile(player, first_hostile)
        else {
            panic!("expected a new encounter");
        };

        assert_eq!(
            registry.join_player_and_hostile(player, second_hostile),
            EncounterJoinResult::Joined(encounter_id)
        );

        assert_eq!(registry.encounter_for(second_hostile), Some(encounter_id));
    }

    #[test]
    fn new_player_joins_hostiles_existing_encounter() {
        let mut registry = CombatEncounterRegistry::default();

        let first_player = TargetableId(1);
        let second_player = TargetableId(2);
        let hostile = TargetableId(100);

        let EncounterJoinResult::Created(encounter_id) =
            registry.join_player_and_hostile(first_player, hostile)
        else {
            panic!("expected a new encounter");
        };

        assert_eq!(
            registry.join_player_and_hostile(second_player, hostile),
            EncounterJoinResult::Joined(encounter_id)
        );

        assert_eq!(registry.encounter_for(second_player), Some(encounter_id));
    }

    #[test]
    fn actors_in_different_encounters_are_not_silently_moved() {
        let mut registry = CombatEncounterRegistry::default();

        let player_one = TargetableId(1);
        let player_two = TargetableId(2);

        let hostile_one = TargetableId(100);
        let hostile_two = TargetableId(101);

        let EncounterJoinResult::Created(first_encounter) =
            registry.join_player_and_hostile(player_one, hostile_one)
        else {
            panic!("expected first encounter");
        };

        let EncounterJoinResult::Created(second_encounter) =
            registry.join_player_and_hostile(player_two, hostile_two)
        else {
            panic!("expected second encounter");
        };

        assert_eq!(
            registry.join_player_and_hostile(player_one, hostile_two),
            EncounterJoinResult::DifferentEncounters {
                player_encounter: first_encounter,
                hostile_encounter: second_encounter,
            }
        );

        assert_eq!(registry.encounter_for(player_one), Some(first_encounter));
        assert_eq!(registry.encounter_for(hostile_two), Some(second_encounter));
    }
}
