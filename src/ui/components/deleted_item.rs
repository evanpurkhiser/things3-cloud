use iocraft::prelude::*;

use crate::{common::ICONS, ids::ThingsId, ui::components::id::Id};

#[derive(Default, Props)]
pub struct DeletedItemProps<'a> {
    pub id: Option<&'a ThingsId>,
    pub id_prefix_len: usize,
    pub title: String,
}

#[component]
pub fn DeletedItem<'a>(props: &DeletedItemProps<'a>) -> impl Into<AnyElement<'a>> {
    element! {
        View(flex_direction: FlexDirection::Row, gap: 1) {
            Id(id: props.id, length: props.id_prefix_len)
            Text(content: ICONS.deleted, color: Color::DarkGrey, wrap: TextWrap::NoWrap)
            Text(content: props.title.clone(), wrap: TextWrap::NoWrap)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::render_element_to_string;

    #[test]
    fn renders_resolved_id_and_title() {
        let id = "A7h5eCi24RvAWKC3Hv3muf".parse::<ThingsId>().unwrap();
        let mut element = element! {
            DeletedItem(id: &id, id_prefix_len: 1usize, title: "Archived task")
        };

        assert_eq!(
            render_element_to_string(&mut element, true),
            "A × Archived task"
        );
    }
}
