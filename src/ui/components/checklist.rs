use iocraft::prelude::*;

use crate::{
    store::ChecklistItem,
    ui::components::{checklist_item::CheckListRow, tasks::TaskLayoutContext},
};

#[derive(Default, Props)]
pub struct CheckListProps<'a> {
    pub items: Option<&'a [ChecklistItem]>,
}

#[component]
pub fn CheckList<'a>(hooks: Hooks, props: &CheckListProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(items) = props.items else {
        return element!(Fragment).into_any();
    };

    let width = hooks.use_context::<TaskLayoutContext>().id_width;
    let id_indent = if width > 0 { width as i32 + 1 } else { 0 };

    // Move past the details rail and its gap, then back to the task ID column.
    let margin_left = -(id_indent + 2);

    let items = items.iter().enumerate().map(move |(i, item)| {
        let is_last = i == items.len() - 1;
        element!(CheckListRow(item, is_last))
    });

    element! {
        View(flex_direction: FlexDirection::Column, margin_left) {
            #(items)
        }
    }
    .into_any()
}
