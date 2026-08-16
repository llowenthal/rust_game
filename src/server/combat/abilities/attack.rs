use crate::plugins::MeleeState;

/// Toggles the persistent Attack / auto-attack state.
pub(crate) fn activate_attack(melee_state: &mut MeleeState) {
    melee_state.toggle();
}
