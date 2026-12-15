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
    let show_ids = id_prefix_len > 0;
    let rows = rows
        .map(|(task, options)| TaskRowSpec::new(task, options, show_ids))
        .collect::<Vec<_>>();

    let column_width = rows
        .iter()
        .map(|row| row.checklist_prefix_len)
        .fold(id_prefix_len, usize::max);

    rows.into_iter()
        .map(move |spec| element! { TaskRow(spec, id_prefix_len: column_width) }.into_any())
}

struct TaskRowSpec<'a> {
    task: &'a Task,
    options: TaskOptions,
    checklist_prefix_len: usize,
}

impl<'a> TaskRowSpec<'a> {
    fn new(task: &'a Task, options: TaskOptions, show_ids: bool) -> Self {
        let show_checklist_ids = show_ids && options.detailed && task.item_type == TaskType::Todo;
        let checklist_prefix_len = if show_checklist_ids {
            checklist::prefix_len(&task.checklist_items)
        } else {
            0
        };

        Self {
            task,
            options,
            checklist_prefix_len,
        }
    }
}

#[derive(Default, Props)]
struct TaskRowProps<'a> {
    spec: Option<TaskRowSpec<'a>>,
    id_prefix_len: usize,
}

#[component]
fn TaskRow<'a>(props: &TaskRowProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(spec) = &props.spec else {
        return element!(Fragment).into_any();
    };

    match spec.task.item_type {
        TaskType::Todo => element! {
            TaskItem(
                task: spec.task,
                options: spec.options,
                id_prefix_len: props.id_prefix_len,
                checklist_prefix_len: spec.checklist_prefix_len,
            )
        }
        .into_any(),
        TaskType::Project => element! {
            ProjectItem(
                project: spec.task,
                options: spec.options,
                id_prefix_len: props.id_prefix_len,
            )
        }
        .into_any(),
        _ => element!(Fragment).into_any(),
    }
}
