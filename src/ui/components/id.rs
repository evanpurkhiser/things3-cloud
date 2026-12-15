use iocraft::prelude::*;

use crate::{ids::ThingsId, ui::components::tasks::TaskRowLayout};

#[derive(Default, Props)]
pub struct IdProps<'a> {
    pub id: Option<&'a ThingsId>,
    pub length: Option<usize>,
}

#[component]
pub fn Id<'a>(hooks: Hooks, props: &IdProps<'a>) -> impl Into<AnyElement<'a>> {
    let length = props
        .length
        .unwrap_or_else(|| TaskRowLayout::from_context(&hooks).id_width);

    let Some(id) = props.id.filter(|_| length > 0) else {
        return element!(Fragment).into_any();
    };

    let content: String = id.to_string().chars().take(length).collect();

    element! {
        Text(content, color: Color::DarkGrey, wrap: TextWrap::NoWrap)
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::render_element_to_string;

    #[test]
    fn only_visible_ids_take_space_in_a_row() {
        let id = "A7h5eCi24RvAWKC3Hv3muf".parse::<ThingsId>().unwrap();
        let mut row = element! {
            View(flex_direction: FlexDirection::Row, gap: 1) {
                Id(id: &id, length: 2usize)
                Id(id: &id)
                Id(id: &id, length: 0usize)
                Id(length: 2usize)
                Text(content: "Task")
            }
        };

        assert_eq!(render_element_to_string(&mut row, true), "A7 Task");
    }
}
