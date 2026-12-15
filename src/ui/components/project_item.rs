use iocraft::prelude::*;

use crate::{
    store::Task,
    ui::components::{
        details_container::DetailsContainer,
        id::Id,
        progress_badge::ProgressBadge,
        task_line::TaskLine,
        tasks::{TaskLayoutContext, TaskOptions},
    },
};

#[derive(Default, Props)]
pub struct ProjectItemProps<'a> {
    pub project: Option<&'a Task>,
    pub options: TaskOptions,
}

#[component]
pub fn ProjectItem<'a>(hooks: Hooks, props: &ProjectItemProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(project) = props.project else {
        return element!(Fragment).into_any();
    };

    let layout = hooks.use_context::<TaskLayoutContext>();
    let details = if props.options.detailed {
        element!(ProjectDetails(project: project)).into_any()
    } else {
        element!(Fragment).into_any()
    };

    element! {
        View(flex_direction: FlexDirection::Row, gap: 1) {
            Id(id: &project.uuid, length: layout.task_id_len, width: layout.id_width)
            View(flex_direction: FlexDirection::Column) {
                ProjectText(project: project, options: props.options)
                #(details)
            }
        }
    }
    .into_any()
}

#[derive(Default, Props)]
struct ProjectTextProps<'a> {
    pub project: Option<&'a Task>,
    pub options: TaskOptions,
}

#[component]
fn ProjectText<'a>(props: &ProjectTextProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(project) = props.project else {
        return element!(Fragment).into_any();
    };

    let options = TaskOptions {
        show_project: false,
        ..props.options
    };

    element! {
        View(flex_direction: FlexDirection::Row, gap: 1) {
            ProgressBadge(project)
            TaskLine(task: project, options)
        }
    }
    .into_any()
}

#[derive(Default, Props)]
struct ProjectDetailsProps<'a> {
    pub project: Option<&'a Task>,
}

#[component]
fn ProjectDetails<'a>(props: &ProjectDetailsProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(project) = props.project else {
        return element!(Fragment).into_any();
    };

    let note_text = project.notes.as_deref().unwrap_or("").trim();
    if note_text.is_empty() {
        return element!(Fragment).into_any();
    }

    element! {
        DetailsContainer {
            Text(content: note_text, wrap: TextWrap::NoWrap, color: Color::DarkGrey)
        }
    }
    .into_any()
}
