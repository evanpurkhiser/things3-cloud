use iocraft::prelude::*;

use crate::{
    ids::matching::longest_shortest_unique_prefix_len,
    store::ChecklistItem,
    ui::components::{checklist_item::CheckListRow, tasks::TaskRowLayout},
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

    let layout = TaskRowLayout::from_context(&hooks);
    let items = items.iter().enumerate().map(move |(i, item)| {
        let is_last = i == items.len() - 1;
        element!(CheckListRow(item, is_last))
    });

    element! {
        View(flex_direction: FlexDirection::Column, padding_left: layout.checklist_indent()) {
            #(items)
        }
    }
    .into_any()
}

pub(super) fn prefix_len(items: &[ChecklistItem]) -> usize {
    let ids = items.iter().map(|i| i.uuid.clone()).collect::<Vec<_>>();
    longest_shortest_unique_prefix_len(&ids)
}
