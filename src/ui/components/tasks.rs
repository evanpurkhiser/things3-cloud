use iocraft::prelude::*;

use crate::{
    store::Task,
    ui::components::{checklist, project_item::ProjectItem, task_item::TaskItem},
    wire::task::TaskType,
};

#[derive(Clone, Copy, Default)]
pub struct TaskOptions {
    pub detailed: bool,
    pub show_project: bool,
    pub show_area: bool,
    pub show_today_markers: bool,
    pub show_staged_today_marker: bool,
}

#[derive(Default, Props)]
pub struct TaskListProps<'a> {
    pub items: Vec<&'a Task>,
    pub id_prefix_len: usize,
    pub options: TaskOptions,
}

#[component]
pub fn TaskList<'a>(props: &TaskListProps<'a>) -> impl Into<AnyElement<'a>> {
    let rows = props.items.iter().map(|&task| (task, props.options));
    let items = task_rows(rows, props.id_prefix_len);

    element! {
        View(flex_direction: FlexDirection::Column) { #(items) }
    }
    .into_any()
}

/// Checklist IDs are unique within their task. Align their connectors with
/// the task markers by reserving the widest visible prefix in the list.
pub(crate) fn task_rows<'a>(
    rows: impl Iterator<Item = (&'a Task, TaskOptions)>,
    id_prefix_len: usize,
) -> impl Iterator<Item = AnyElement<'a>> {
    let rows = rows
        .map(|(task, options)| {
            let checklist_prefix_len =
                if id_prefix_len > 0 && options.detailed && task.item_type == TaskType::Todo {
                    checklist::prefix_len(&task.checklist_items)
                } else {
                    0
                };

            (task, options, checklist_prefix_len)
        })
        .collect::<Vec<_>>();

    let id_prefix_len = rows
        .iter()
        .map(|(_, _, len)| *len)
        .fold(id_prefix_len, usize::max);

    rows.into_iter().map(
        move |(task, options, checklist_prefix_len)| match task.item_type {
            TaskType::Todo => element! {
                TaskItem(task, options, id_prefix_len, checklist_prefix_len)
            }
            .into_any(),
            TaskType::Project => element! {
                ProjectItem(project: task, options, id_prefix_len)
            }
            .into_any(),
            _ => element!(Fragment).into_any(),
        },
    )
}
