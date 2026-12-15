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

    let notes = task.notes.as_deref().unwrap_or("").trim();
    let has_checklist = props.options.detailed && !task.checklist_items.is_empty();
    let details = (props.options.detailed && !notes.is_empty()).then(|| {
        element! {
            DetailsContainer(continues: has_checklist) {
                Text(content: notes, color: Color::DarkGrey)
            }
        }
    });

    let checklist = has_checklist.then(|| {
        let padding = props.id_prefix_len.saturating_sub(props.checklist_prefix_len);
        element! {
            View(padding_left: padding as u32) {
                CheckList(items: task.checklist_items.as_slice(), id_prefix_len: props.checklist_prefix_len)
            }
        }
    });

    element! {
        View(flex_direction: FlexDirection::Column) {
            View(flex_direction: FlexDirection::Row, gap: 1) {
                Id(id: &task.uuid, length: props.id_prefix_len)
                View(flex_direction: FlexDirection::Column) {
                    View(flex_direction: FlexDirection::Row, gap: 1) {
                        Text(content: checkbox_str(task), color: Color::DarkGrey)
                        TaskLine(task, options: props.options)
                    }
                    #(details)
                }
            }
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
