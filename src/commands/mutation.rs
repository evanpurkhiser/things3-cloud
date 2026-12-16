use anyhow::{Context, Result};

use crate::{
    ids::ThingsId,
    store::{RawState, Task, ThingsStore, fold_item},
    wire::wire_object::WireItem,
};

#[derive(Debug)]
pub(super) struct TaskMutationPlan {
    // A write may also update siblings or checklist items outside the result list.
    pub ids: Vec<ThingsId>,
    pub changes: WireItem,
}

impl TaskMutationPlan {
    pub fn projected_store(&self, mut state: RawState) -> ThingsStore {
        fold_item(self.changes.clone(), &mut state);
        ThingsStore::from_raw_state(&state)
    }

    pub fn affected_tasks<'a>(&self, store: &'a ThingsStore) -> Result<Vec<&'a Task>> {
        self.ids
            .iter()
            .map(|id| {
                store
                    .tasks_by_uuid
                    .get(id)
                    .with_context(|| format!("Missing task {id} in projected state"))
            })
            .collect()
    }
}
