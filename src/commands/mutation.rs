use std::sync::Arc;

use anyhow::{Context as _, Result};
use chrono::{DateTime, Utc};
use iocraft::prelude::*;

use crate::{
    ids::ThingsId,
    store::{RawState, ThingsStore, fold_item},
    ui::{
        components::{
            mutation_result::MutationResult,
            tasks::{TaskList, TaskOptions},
        },
        render_element_to_string,
    },
    wire::wire_object::WireItem,
};

#[derive(Debug)]
pub(super) struct TaskMutationPlan {
    // A write may also update siblings or checklist items outside the result list.
    pub ids: Vec<ThingsId>,
    pub changes: WireItem,
}

impl TaskMutationPlan {
    pub fn render(
        &self,
        mut state: RawState,
        today: DateTime<Utc>,
        no_color: bool,
        action: &str,
        detail: Option<String>,
    ) -> Result<String> {
        fold_item(self.changes.clone(), &mut state);
        let store = Arc::new(ThingsStore::from_raw_state(&state));
        let items = self
            .ids
            .iter()
            .map(|id| {
                store
                    .tasks_by_uuid
                    .get(id)
                    .with_context(|| format!("Missing task {id} in projected state"))
            })
            .collect::<Result<Vec<_>>>()?;
        let id_prefix_len = store.unique_prefix_length(&self.ids);
        let options = TaskOptions {
            detailed: true,
            show_project: true,
            show_area: true,
            show_today_markers: true,
            ..Default::default()
        };

        let result = element! {
            MutationResult(action, detail) {
                TaskList(items, id_prefix_len, options)
            }
        };

        let mut ui = element! {
            ContextProvider(value: Context::owned(store.clone())) {
                ContextProvider(value: Context::owned(today)) { #(result) }
            }
        };
        Ok(render_element_to_string(&mut ui, no_color))
    }
}
