use std::sync::Arc;

use chrono::{DateTime, Utc};
use iocraft::prelude::*;

use crate::{
    common::ICONS,
    store::{Task, ThingsStore},
    ui::components::{deadline_badge::DeadlineBadge, tags_badge::TagsBadge, tasks::TaskOptions},
};

#[derive(Default, Props)]
pub struct TaskLineProps<'a> {
    pub task: Option<&'a Task>,
    pub options: TaskOptions,
}

#[component]
pub fn TaskLine<'a>(hooks: Hooks, props: &TaskLineProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(task) = props.task else {
        return element!(Fragment).into_any();
    };

    let store = hooks.use_context::<Arc<ThingsStore>>().clone();
    let today = *hooks.use_context::<DateTime<Utc>>();

    let leading = vec![
        marker_element(task, &today, props.options),
        title_element(task),
    ];

    let context = vec![
        element! { TagsBadge(tags: task.tags.clone()) }.into_any(),
        context_element(task, store.as_ref(), props.options),
        element! { DeadlineBadge(deadline: task.deadline) }.into_any(),
    ];

    element! {
        View(flex_direction: FlexDirection::Row, gap: 2) {
            View(flex_direction: FlexDirection::Row, gap: 1) { #(leading) }
            View(flex_direction: FlexDirection::Row, gap: 1) { #(context) }
        }
    }
    .into_any()
}

fn marker_element<'a>(task: &Task, today: &DateTime<Utc>, options: TaskOptions) -> AnyElement<'a> {
    if options.show_today_markers {
        if task.evening {
            return element! { Text(content: ICONS.evening, color: Color::Blue) }.into_any();
        }
        if task.is_today(today) {
            return element! { Text(content: ICONS.today, color: Color::Yellow) }.into_any();
        }
    }

    if options.show_staged_today_marker && task.is_staged_for_today(today) {
        return element! { Text(content: ICONS.today_staged, color: Color::Yellow) }.into_any();
    }

    element!(Fragment).into_any()
}

fn title_element<'a>(task: &Task) -> AnyElement<'a> {
    if task.title.trim().is_empty() {
        return element!(Text(content: "(untitled)", color: Color::DarkGrey)).into_any();
    }

    let content = task.title.clone();
    element!(Text(content: content)).into_any()
}

fn context_element<'a>(task: &Task, store: &ThingsStore, options: TaskOptions) -> AnyElement<'a> {
    if options.show_project
        && let Some(proj) = store.effective_project_uuid(task)
    {
        let title = store.resolve_project_title(&proj);
        return element! {
            Text(content: format!("[{} {}]", ICONS.project, title), color: Color::DarkGrey)
        }
        .into_any();
    }

    if options.show_area
        && let Some(area) = store.effective_area_uuid(task)
    {
        let title = store.resolve_area_title(&area);
        return element! {
            Text(content: format!("[{} {}]", ICONS.area, title), color: Color::DarkGrey)
        }
        .into_any();
    }

    element!(Fragment).into_any()
}
