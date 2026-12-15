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

    let marker = task_marker(task, &today, props.options)
        .map(|(content, color)| element!(Text(content, color)));
    let context = task_context(task, &store, props.options)
        .map(|content| element!(Text(content, color: Color::DarkGrey)));
    let (title, color) = if task.title.trim().is_empty() {
        ("(untitled)", Some(Color::DarkGrey))
    } else {
        (task.title.as_str(), None)
    };

    element! {
        View(flex_direction: FlexDirection::Row, gap: 2) {
            View(flex_direction: FlexDirection::Row, gap: 1) {
                #(marker)
                Text(content: title, color)
            }
            View(flex_direction: FlexDirection::Row, gap: 1) {
                TagsBadge(tags: task.tags.clone())
                #(context)
                DeadlineBadge(deadline: task.deadline)
            }
        }
    }
    .into_any()
}

fn task_marker(
    task: &Task,
    today: &DateTime<Utc>,
    options: TaskOptions,
) -> Option<(&'static str, Color)> {
    if options.show_today_markers && task.evening {
        return Some((ICONS.evening, Color::Blue));
    }

    if options.show_today_markers && task.is_today(today) {
        return Some((ICONS.today, Color::Yellow));
    }

    if options.show_staged_today_marker && task.is_staged_for_today(today) {
        return Some((ICONS.today_staged, Color::Yellow));
    }

    None
}

fn task_context(task: &Task, store: &ThingsStore, options: TaskOptions) -> Option<String> {
    if options.show_project
        && !task.is_project()
        && let Some(project) = store.effective_project_uuid(task)
    {
        let title = store.resolve_project_title(&project);
        return Some(format!("[{} {title}]", ICONS.project));
    }

    if options.show_area
        && let Some(area) = store.effective_area_uuid(task)
    {
        let title = store.resolve_area_title(&area);
        return Some(format!("[{} {title}]", ICONS.area));
    }

    None
}
