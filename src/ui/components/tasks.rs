use std::{collections::HashMap, sync::Arc};

use iocraft::prelude::*;

use crate::{
    ids::{ThingsId, matching::shortest_unique_prefixes},
    store::{Task, ThingsStore},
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

#[derive(Default)]
pub(super) struct TaskListContext {
    pub id_width: usize,
    pub id_prefixes: HashMap<ThingsId, String>,
}

#[derive(Default, Props)]
pub struct TaskListProps<'a> {
    pub items: Vec<&'a Task>,
    pub id_prefix_len: usize,
    pub options: TaskOptions,
}

#[component]
pub fn TaskList<'a>(hooks: Hooks, props: &TaskListProps<'a>) -> impl Into<AnyElement<'a>> {
    let store = hooks.use_context::<Arc<ThingsStore>>();
    let rows = props.items.iter().map(|&task| TaskRowSpec {
        task,
        options: props.options,
    });
    let items = task_rows(&store, rows, props.id_prefix_len);

    element! {
        View(flex_direction: FlexDirection::Column) { #(items) }
    }
    .into_any()
}

pub(crate) struct TaskRowSpec<'a> {
    pub task: &'a Task,
    pub options: TaskOptions,
}

pub(crate) fn task_rows<'a>(
    store: &ThingsStore,
    rows: impl Iterator<Item = TaskRowSpec<'a>>,
    id_prefix_len: usize,
) -> AnyElement<'a> {
    let rows = rows.collect::<Vec<_>>();
    let context = task_list_context(store, &rows, id_prefix_len);
    let items = rows.into_iter().map(|row| {
        element! { TaskRow(task: row.task, options: row.options) }
    });

    element! {
        ContextProvider(value: Context::owned(context)) {
            #(items)
        }
    }
    .into_any()
}

/// Task IDs are unique across the store. Checklist IDs only need to be
/// unique within their parent task, even when several tasks share a column.
fn task_list_context(
    store: &ThingsStore,
    rows: &[TaskRowSpec],
    min_width: usize,
) -> TaskListContext {
    if min_width == 0 {
        return TaskListContext::default();
    }

    let mut id_prefixes = HashMap::new();

    for row in rows {
        let task = row.task;
        if let Some(prefix) = store.short_ids.get(&task.uuid) {
            id_prefixes.insert(task.uuid.clone(), prefix.clone());
        }

        if !row.options.detailed
            || task.item_type != TaskType::Todo
            || task.checklist_items.is_empty()
        {
            continue;
        }

        let ids = task
            .checklist_items
            .iter()
            .map(|item| item.uuid.clone())
            .collect::<Vec<_>>();
        id_prefixes.extend(shortest_unique_prefixes(&ids));
    }

    let id_width = id_prefixes
        .values()
        .map(String::len)
        .fold(min_width, usize::max);
    TaskListContext {
        id_width,
        id_prefixes,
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
