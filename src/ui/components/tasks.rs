use iocraft::prelude::*;

use crate::{
    ids::matching::longest_shortest_unique_prefix_len,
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
    let rows = props.items.iter().map(|&task| TaskRowSpec {
        task,
        options: props.options,
    });
    let items = task_rows(rows, props.id_prefix_len);

    element! {
        View(flex_direction: FlexDirection::Column) { #(items) }
    }
    .into_any()
}

pub(crate) struct TaskRowSpec<'a> {
    pub task: &'a Task,
    pub options: TaskOptions,
}

pub(super) struct TaskLayoutContext {
    pub id_width: usize,
    pub task_id_len: usize,
    pub checklist_id_len: usize,
}

// Task prefixes are shared across the group. Each checklist resolves its
// own prefixes, but all visible rows share the same column width.
pub(crate) fn task_rows<'a>(
    rows: impl Iterator<Item = TaskRowSpec<'a>>,
    task_id_len: usize,
) -> impl Iterator<Item = AnyElement<'a>> {
    let rows = rows
        .map(|row| {
            let length = row.checklist_id_len(task_id_len > 0);
            (row, length)
        })
        .collect::<Vec<_>>();

    let id_width = rows
        .iter()
        .map(|(_, len)| *len)
        .fold(task_id_len, usize::max);

    rows.into_iter().map(move |(row, checklist_id_len)| {
        let layout = TaskLayoutContext {
            id_width,
            task_id_len,
            checklist_id_len,
        };

        let item = match row.task.item_type {
            TaskType::Todo => element!(TaskItem(task: row.task, options: row.options)).into_any(),
            TaskType::Project => {
                element!(ProjectItem(project: row.task, options: row.options)).into_any()
            }
            _ => return element!(Fragment).into_any(),
        };

        element! {
            ContextProvider(value: Context::owned(layout)) { #(item) }
        }
        .into_any()
    })
}

impl TaskRowSpec<'_> {
    fn checklist_id_len(&self, show_ids: bool) -> usize {
        if !show_ids || !self.options.detailed || self.task.item_type != TaskType::Todo {
            return 0;
        }

        let ids = self
            .task
            .checklist_items
            .iter()
            .map(|item| item.uuid.clone())
            .collect::<Vec<_>>();
        longest_shortest_unique_prefix_len(&ids)
    }
}
