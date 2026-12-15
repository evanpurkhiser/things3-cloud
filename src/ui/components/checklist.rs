use iocraft::prelude::*;

use crate::{store::ChecklistItem, ui::components::checklist_item::CheckListRow};

#[derive(Default, Props)]
pub struct CheckListProps<'a> {
    pub items: Option<&'a [ChecklistItem]>,
}

#[component]
pub fn CheckList<'a>(props: &CheckListProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(items) = props.items else {
        return element!(Fragment).into_any();
    };

    let items = items.iter().enumerate().map(move |(i, item)| {
        let is_last = i == items.len() - 1;
        element!(CheckListRow(item, is_last))
    });

    element! {
        View(flex_direction: FlexDirection::Column) {
            #(items)
        }
    }
    .into_any()
}
