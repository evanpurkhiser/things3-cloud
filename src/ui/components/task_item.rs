use iocraft::prelude::*;

use crate::{
    common::ICONS,
    store::Task,
    ui::components::{
        checklist::CheckList,
        details_container::DetailsContainer,
        id::Id,
        task_line::TaskLine,
        tasks::{TaskLayoutContext, TaskOptions},
    },
};

#[derive(Default, Props)]
pub struct TaskItemProps<'a> {
    pub task: Option<&'a Task>,
    pub options: TaskOptions,
}

#[component]
pub fn TaskItem<'a>(hooks: Hooks, props: &TaskItemProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(task) = props.task else {
        return element!(Fragment).into_any();
    };

    let layout = hooks.use_context::<TaskLayoutContext>();
    let details = props.options.detailed.then(|| element!(TaskDetails(task)));

    element! {
        View(flex_direction: FlexDirection::Row, gap: 1) {
            Id(id: &task.uuid, length: layout.task_id_len, width: layout.id_width)
            View(flex_direction: FlexDirection::Column) {
                TaskText(task, options: props.options)
                #(details)
            }
        }
    }
    .into_any()
}

#[derive(Default, Props)]
struct TaskTextProps<'a> {
    pub task: Option<&'a Task>,
    pub options: TaskOptions,
}

#[component]
fn TaskText<'a>(props: &TaskTextProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(task) = props.task else {
        return element!(Fragment).into_any();
    };

    element! {
        View(flex_direction: FlexDirection::Row, gap: 1) {
            Text(content: checkbox_str(task), color: Color::DarkGrey)
            TaskLine(task, options: props.options)
        }
    }
    .into_any()
}

#[derive(Default, Props)]
struct TaskDetailProps<'a> {
    pub task: Option<&'a Task>,
}

#[component]
fn TaskDetails<'a>(props: &TaskDetailProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(task) = props.task else {
        return element!(Fragment).into_any();
    };

    let notes = task.notes.as_deref().unwrap_or("").trim();
    let has_checklist = !task.checklist_items.is_empty();

    if notes.is_empty() && !has_checklist {
        return element!(Fragment).into_any();
    }

    let notes = (!notes.is_empty()).then(|| element!(Text(content: notes, color: Color::DarkGrey)));
    let checklist =
        has_checklist.then(|| element!(CheckList(items: task.checklist_items.as_slice())));

    element! {
        DetailsContainer {
            View(flex_direction: FlexDirection::Column, gap: 1) {
                #(notes)
                #(checklist)
            }
        }
    }
    .into_any()
}

fn checkbox_str(task: &Task) -> &'static str {
    if task.is_completed() {
        ICONS.task_done
    } else if task.is_canceled() {
        ICONS.task_canceled
    } else if task.in_someday() {
        ICONS.task_someday
    } else {
        ICONS.task_open
    }
}
