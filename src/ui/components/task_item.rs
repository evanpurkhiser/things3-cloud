use iocraft::prelude::*;

use crate::{
    common::ICONS,
    store::Task,
    ui::components::{
        checklist::CheckList, details_container::DetailsContainer, id::Id, task_line::TaskLine,
        tasks::TaskOptions,
    },
};

#[derive(Default, Props)]
pub struct TaskItemProps<'a> {
    pub task: Option<&'a Task>,
    pub options: TaskOptions,
    pub id_prefix_len: usize,
    pub checklist_prefix_len: usize,
}

#[component]
pub fn TaskItem<'a>(props: &TaskItemProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(task) = props.task else {
        return element!(Fragment).into_any();
    };

    let summary = element! {
        View(flex_direction: FlexDirection::Row, gap: 1) {
            Id(id: &task.uuid, length: props.id_prefix_len)
            Text(content: checkbox_str(task), color: Color::DarkGrey)
            TaskLine(task, options: props.options)
        }
    };

    if !props.options.detailed {
        return summary.into_any();
    }

    element! {
        View(flex_direction: FlexDirection::Column) {
            #(summary)
            TaskDetails(
                task,
                id_prefix_len: props.id_prefix_len,
                checklist_prefix_len: props.checklist_prefix_len,
            )
        }
    }
    .into_any()
}

#[derive(Default, Props)]
struct TaskDetailsProps<'a> {
    task: Option<&'a Task>,
    id_prefix_len: usize,
    checklist_prefix_len: usize,
}

#[component]
fn TaskDetails<'a>(props: &TaskDetailsProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(task) = props.task else {
        return element!(Fragment).into_any();
    };

    let notes = task.notes.as_deref().unwrap_or("").trim();
    let has_checklist = !task.checklist_items.is_empty();

    if notes.is_empty() && !has_checklist {
        return element!(Fragment).into_any();
    }

    let notes_indent = match props.id_prefix_len {
        0 => 0,
        width => width as u32 + 1,
    };
    let notes_view = (!notes.is_empty()).then(|| {
        element! {
            View(padding_left: notes_indent) {
                DetailsContainer(continues: has_checklist) {
                    Text(content: notes, color: Color::DarkGrey)
                }
            }
        }
    });

    let checklist_indent = props
        .id_prefix_len
        .saturating_sub(props.checklist_prefix_len);
    let checklist = has_checklist.then(|| {
        element! {
            View(padding_left: checklist_indent as u32) {
                CheckList(
                    items: task.checklist_items.as_slice(),
                    id_prefix_len: props.checklist_prefix_len,
                )
            }
        }
    });

    element! {
        View(flex_direction: FlexDirection::Column) {
            #(notes_view)
            #(checklist)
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
