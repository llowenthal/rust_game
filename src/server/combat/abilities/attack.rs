use crate::plugins::AutoAttackState;

pub(crate) fn toggle_auto_attack(auto_attack: &mut AutoAttackState) {
    auto_attack.toggle();
}
