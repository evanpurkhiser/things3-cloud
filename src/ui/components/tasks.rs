use std::collections::HashMap;

use iocraft::prelude::*;

use crate::{
    ids::{ThingsId, matching::shortest_unique_prefixes},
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
    let show_ids = id_prefix_len > 0;
    let rows = rows
        .map(|(task, options)| TaskRowSpec::new(task, options, show_ids))
        .collect::<Vec<_>>();

    let column_width = rows
        .iter()
        .flat_map(|row| row.checklist_ids.values())
        .map(String::len)
        .fold(id_prefix_len, usize::max);

    rows.into_iter().map(move |row| {
        let layout = TaskRowLayout {
            id_width: column_width,
            checklist_ids: row.checklist_ids,
        };

        element! {
            ContextProvider(value: Context::owned(layout)) {
                TaskRow(task: row.task, options: row.options)
            }
        }
        .into_any()
    })
}

struct TaskRowSpec<'a> {
    task: &'a Task,
    options: TaskOptions,
    checklist_ids: HashMap<ThingsId, String>,
}

impl<'a> TaskRowSpec<'a> {
    fn new(task: &'a Task, options: TaskOptions, show_ids: bool) -> Self {
        let show_checklist = options.detailed && task.item_type == TaskType::Todo;
        let checklist_ids = if show_ids && show_checklist {
            let ids = task
                .checklist_items
                .iter()
                .map(|item| item.uuid.clone())
                .collect::<Vec<_>>();
            shortest_unique_prefixes(&ids)
        } else {
            HashMap::new()
        };

        Self {
            task,
            options,
            checklist_ids,
        }
    }
}

pub(super) struct TaskRowLayout {
    pub id_width: usize,
    pub checklist_ids: HashMap<ThingsId, String>,
}

impl TaskRowLayout {
    pub fn notes_indent(&self) -> u32 {
        match self.id_width {
            0 => 0,
            width => width as u32 + 1,
        }
    }
}

#[derive(Default, Props)]
struct TaskRowProps<'a> {
    task: Option<&'a Task>,
    options: TaskOptions,
}

#[component]
fn TaskRow<'a>(props: &TaskRowProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(task) = props.task else {
        return element!(Fragment).into_any();
    };

    match task.item_type {
        TaskType::Todo => element! { TaskItem(task, options: props.options) }.into_any(),
        TaskType::Project => {
            element! { ProjectItem(project: task, options: props.options) }.into_any()
        }
        _ => element!(Fragment).into_any(),
    }
}
