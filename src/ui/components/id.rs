use iocraft::prelude::*;

use crate::ids::ThingsId;

#[derive(Default, Props)]
pub struct IdProps<'a> {
    pub id: Option<&'a ThingsId>,
    pub length: usize,
    pub width: usize,
}

#[component]
pub fn Id<'a>(props: &IdProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some(id) = props.id.filter(|_| props.length > 0) else {
        return element!(Fragment).into_any();
    };

    let content: String = id.to_string().chars().take(props.length).collect();

    let width = props.width.max(props.length) as u32;

    element! {
        View(width, flex_direction: FlexDirection::Column) {
            Text(content, align: TextAlign::Right, color: Color::DarkGrey, wrap: TextWrap::NoWrap)
        }
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::render_element_to_string;

    #[test]
    fn right_aligns_a_prefix_in_a_wider_column() {
        let id = "A7h5eCi24RvAWKC3Hv3muf".parse::<ThingsId>().unwrap();
        let mut row = element! { Id(id: &id, length: 2usize, width: 5usize) };

        assert_eq!(render_element_to_string(&mut row, true), "   A7");
    }

    #[test]
    fn only_visible_ids_take_space_in_a_row() {
        let id = "A7h5eCi24RvAWKC3Hv3muf".parse::<ThingsId>().unwrap();
        let mut row = element! {
            View(flex_direction: FlexDirection::Row, gap: 1) {
                Id(id: &id, length: 2usize)
                Id(id: &id, length: 0usize)
                Id(length: 2usize)
                Text(content: "Task")
            }
        };

        assert_eq!(render_element_to_string(&mut row, true), "A7 Task");
    }
}
