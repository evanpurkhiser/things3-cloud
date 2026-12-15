use std::{collections::HashSet, sync::Arc};

use iocraft::prelude::*;

use crate::{
    common::ICONS,
    store::{Task, ThingsStore},
    ui::components::{
        empty_text::EmptyText,
        tasks::{TaskList, TaskOptions},
    },
};

#[derive(Clone)]
pub struct FindRow<'a> {
    pub task: &'a Task,
    pub force_detailed: bool,
}

#[derive(Default, Props)]
pub struct FindViewProps<'a> {
    pub rows: Vec<FindRow<'a>>,
    pub detailed: bool,
}

#[component]
pub fn FindView<'a>(hooks: Hooks, props: &FindViewProps<'a>) -> impl Into<AnyElement<'a>> {
    let store = hooks.use_context::<Arc<ThingsStore>>();

    if props.rows.is_empty() {
        return element! { EmptyText(content: "No matching tasks.") }.into_any();
    }

    let ids = props
        .rows
        .iter()
        .map(|row| &row.task.uuid)
        .collect::<Vec<_>>();
    let id_prefix_len = store.unique_prefix_length(&ids);

    let count = props.rows.len();
    let label = if count == 1 { "task" } else { "tasks" };

    let items = props.rows.iter().map(|row| row.task).collect::<Vec<_>>();
    let expanded_ids = props
        .rows
        .iter()
        .filter(|row| row.force_detailed)
        .map(|row| &row.task.uuid)
        .collect::<HashSet<_>>();
    let options = TaskOptions {
        detailed: props.detailed,
        show_project: true,
        show_today_markers: true,
        ..Default::default()
    };

    element! {
        View(flex_direction: FlexDirection::Column, gap: 1) {
            Text(
                content: format!("{} Find  ({} {})", ICONS.find, count, label),
                wrap: TextWrap::NoWrap,
                color: Color::Cyan,
                weight: Weight::Bold,
            )
            View(flex_direction: FlexDirection::Column, padding_left: 2) {
                TaskList(items, expanded_ids, id_prefix_len, options)
            }
        }
    }
    .into_any()
}
