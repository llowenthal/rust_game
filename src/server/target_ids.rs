use bevy::prelude::*;

use crate::shared::TargetableId;

/// Starting point for server-controlled actors.
///
/// Players currently use their Netcode IDs, so enemies/NPCs
/// use a separate high-number range.
const FIRST_SERVER_TARGET_ID: u64 = 10_000;

/// Allocates unique TargetableId values for server-controlled actors.
///
/// This resource is authoritative and only exists on the server.
#[derive(Resource, Debug)]
pub struct TargetableIdAllocator {
    next_id: u64,
}

impl Default for TargetableIdAllocator {
    fn default() -> Self {
        Self {
            next_id: FIRST_SERVER_TARGET_ID,
        }
    }
}

impl TargetableIdAllocator {
    pub fn allocate(&mut self) -> TargetableId {
        let id = TargetableId(self.next_id);

        self.next_id += 1;

        id
    }
}
