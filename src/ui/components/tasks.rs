use std::collections::HashSet;

use iocraft::prelude::*;

use crate::{
    ids::{ThingsId, matching::longest_shortest_unique_prefix_len},
    store::Task,
    ui::components::{project_item::ProjectItem, task_item::TaskItem},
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
    pub expanded_ids: HashSet<&'a ThingsId>,
    pub id_prefix_len: usize,
    pub options: TaskOptions,
}

pub(super) struct TaskLayoutContext {
    pub id_width: usize,
    pub task_id_len: usize,
    pub checklist_id_len: usize,
}

#[component]
pub fn TaskList<'a>(props: &TaskListProps<'a>) -> impl Into<AnyElement<'a>> {
    let task_id_len = props.id_prefix_len;
    let rows = props
        .items
        .iter()
        .map(|&task| {
            let options = TaskOptions {
                detailed: props.options.detailed || props.expanded_ids.contains(&task.uuid),
                ..props.options
            };
            let length = checklist_id_len(task, options.detailed && task_id_len > 0);
            (task, options, length)
        })
        .collect::<Vec<_>>();

    // Each checklist has its own prefix length, but all rows share one ID column.
    let id_width = rows
        .iter()
        .map(|(_, _, length)| *length)
        .fold(task_id_len, usize::max);

    let items = rows.into_iter().map(|(task, options, checklist_id_len)| {
        let layout = TaskLayoutContext {
            id_width,
            task_id_len,
            checklist_id_len,
        };
        let item = match task.item_type {
            TaskType::Todo => element!(TaskItem(task, options)).into_any(),
            TaskType::Project => element!(ProjectItem(project: task, options)).into_any(),
            _ => return element!(Fragment).into_any(),
        };

        element! {
            ContextProvider(value: Context::owned(layout)) { #(item) }
        }
        .into_any()
    });

    element! {
        View(flex_direction: FlexDirection::Column) { #(items) }
    }
    .into_any()
}

fn checklist_id_len(task: &Task, show_ids: bool) -> usize {
    if !show_ids || task.item_type != TaskType::Todo {
        return 0;
    }

    let ids = task
        .checklist_items
        .iter()
        .map(|item| item.uuid.clone())
        .collect::<Vec<_>>();
    longest_shortest_unique_prefix_len(&ids)
}
