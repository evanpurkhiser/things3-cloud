use std::sync::Arc;

use iocraft::prelude::*;

use crate::{
    store::{Task, ThingsStore},
    ui::components::{
        mutation_result::MutationResult,
        tasks::{TaskList, TaskOptions},
    },
};

#[derive(Default, Props)]
pub struct TaskMutationViewProps<'a> {
    pub action: &'a str,
    pub detail: Option<String>,
    pub items: Vec<&'a Task>,
}

#[component]
pub fn TaskMutationView<'a>(
    hooks: Hooks,
    props: &TaskMutationViewProps<'a>,
) -> impl Into<AnyElement<'a>> {
    let store = hooks.use_context::<Arc<ThingsStore>>();
    let ids = props
        .items
        .iter()
        .map(|task| &task.uuid)
        .collect::<Vec<_>>();
    let id_prefix_len = store.unique_prefix_length(&ids);
    let options = TaskOptions {
        detailed: true,
        show_project: true,
        show_area: true,
        show_today_markers: true,
        ..Default::default()
    };

    element! {
        MutationResult(action: props.action, detail: props.detail.clone()) {
            TaskList(items: props.items.clone(), id_prefix_len, options)
        }
    }
    .into_any()
}
