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
    let summary = element! {
        View(flex_direction: FlexDirection::Row, gap: 1) {
            ProgressBadge(project)
            TaskLine(task: project, options: props.options)
        }
    };

    let notes = project.notes.as_deref().unwrap_or("").trim();
    let details = (props.options.detailed && !notes.is_empty()).then(|| {
        element! {
            DetailsContainer {
                Text(content: notes, wrap: TextWrap::NoWrap, color: Color::DarkGrey)
            }
        }
    });

    let body = element! {
        View(flex_direction: FlexDirection::Column) {
            #(summary)
            #(details)
        }
    };

    element! {
        View(flex_direction: FlexDirection::Row, gap: 1) {
            Id(id: &project.uuid, length: layout.task_id_len, width: layout.id_width)
            #(body)
        }
    }
    .into_any()
}
