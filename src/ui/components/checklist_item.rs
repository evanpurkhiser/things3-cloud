use iocraft::prelude::*;

use crate::{
    common::ICONS,
    store::ChecklistItem,
    ui::components::{id::Id, tasks::TaskLayoutContext},
};

#[derive(Default, Props)]
pub struct CheckListRowProps<'a> {
    pub item: Option<&'a ChecklistItem>,
    pub is_last: bool,
}

#[component]
pub fn CheckListRow<'a>(hooks: Hooks, props: &CheckListRowProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(item) = props.item else {
        return element!(Fragment).into_any();
    };

    let layout = hooks.use_context::<TaskLayoutContext>();
    let connector = if props.is_last { "└╴" } else { "├╴" };

    element!(View {
        View(flex_direction: FlexDirection::Row, gap: 1) {
            Id(id: &item.uuid, length: layout.checklist_id_len, width: layout.id_width)
            Text(content: connector, color: Color::DarkGrey)
        }
        View(flex_direction: FlexDirection::Row, gap: 1) {
            Text(content: checklist_icon(item), color: Color::DarkGrey)
            Text(content: item.title.clone())
        }
    })
    .into_any()
}

fn checklist_icon(item: &ChecklistItem) -> &'static str {
    if item.is_completed() {
        ICONS.checklist_done
    } else if item.is_canceled() {
        ICONS.checklist_canceled
    } else {
        ICONS.checklist_open
    }
}
