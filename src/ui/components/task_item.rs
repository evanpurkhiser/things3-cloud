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
    let summary = element! {
        View(flex_direction: FlexDirection::Row, gap: 1) {
            Id(id: &task.uuid, length: layout.task_id_len, width: layout.id_width)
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
            TaskDetails(task)
        }
    }
    .into_any()
}

#[derive(Default, Props)]
struct TaskDetailsProps<'a> {
    task: Option<&'a Task>,
}

#[component]
fn TaskDetails<'a>(hooks: Hooks, props: &TaskDetailsProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(task) = props.task else {
        return element!(Fragment).into_any();
    };

    let notes = task.notes.as_deref().unwrap_or("").trim();
    let has_checklist = !task.checklist_items.is_empty();

    if notes.is_empty() && !has_checklist {
        return element!(Fragment).into_any();
    }

    let notes_view = (!notes.is_empty()).then(|| {
        let width = hooks.use_context::<TaskLayoutContext>().id_width;
        let id_column = (width > 0).then(|| element! { View(width: width as u32) {} });

        element! {
            View(flex_direction: FlexDirection::Row, gap: 1) {
                #(id_column)
                DetailsContainer(continues: has_checklist) {
                    Text(content: notes, color: Color::DarkGrey)
                }
            }
        }
    });

    let checklist = has_checklist.then(|| {
        element! { CheckList(items: task.checklist_items.as_slice()) }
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
