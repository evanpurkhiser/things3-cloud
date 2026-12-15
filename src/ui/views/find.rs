use std::sync::Arc;

use iocraft::prelude::*;

use crate::{
    common::ICONS,
    store::{Task, ThingsStore},
    ui::components::{
        empty_text::EmptyText,
        tasks::{TaskOptions, TaskRowSpec, task_rows},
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
    let store = hooks.use_context::<Arc<ThingsStore>>().clone();

    if props.rows.is_empty() {
        return element! { EmptyText(content: "No matching tasks.") }.into_any();
    }

    let ids = props
        .rows
        .iter()
        .map(|row| row.task.uuid.clone())
        .collect::<Vec<_>>();
    let id_prefix_len = store.unique_prefix_length(&ids);

    let count = props.rows.len();
    let label = if count == 1 { "task" } else { "tasks" };

    let rows = props.rows.iter().map(|row| {
        let options = TaskOptions {
            detailed: props.detailed || row.force_detailed,
            show_project: true,
            show_today_markers: true,
            ..Default::default()
        };

        TaskRowSpec {
            task: row.task,
            options,
        }
    });
    let body = task_rows(&store, rows, id_prefix_len);

    element! {
        View(flex_direction: FlexDirection::Column, gap: 1) {
            Text(
                content: format!("{} Find  ({} {})", ICONS.find, count, label),
                wrap: TextWrap::NoWrap,
                color: Color::Cyan,
                weight: Weight::Bold,
            )
            View(flex_direction: FlexDirection::Column, padding_left: 2) {
                #(body)
            }
        }
    }
    .into_any()
}
