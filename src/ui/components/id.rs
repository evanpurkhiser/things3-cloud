use std::sync::Arc;

use iocraft::prelude::*;

use crate::{ids::ThingsId, store::ThingsStore, ui::components::tasks::TaskRowLayout};

#[derive(Default, Props)]
pub struct IdProps<'a> {
    pub id: Option<&'a ThingsId>,
    pub length: Option<usize>,
}

#[component]
pub fn Id<'a>(hooks: Hooks, props: &IdProps<'a>) -> impl Into<AnyElement<'a>> {
    let Some((width, content)) = display_id(&hooks, props) else {
        return element!(Fragment).into_any();
    };

    element! {
        View(width: width as u32, flex_direction: FlexDirection::Column) {
            Text(content, align: TextAlign::Right, color: Color::DarkGrey, wrap: TextWrap::NoWrap)
        }
    }
    .into_any()
}

fn display_id(hooks: &Hooks, props: &IdProps) -> Option<(usize, String)> {
    let id = props.id?;

    if let Some(length) = props.length {
        return (length > 0).then(|| (length, id.to_string().chars().take(length).collect()));
    }

    let layout = hooks.try_use_context::<TaskRowLayout>()?;
    if layout.id_width == 0 {
        return None;
    }

    let store = hooks.use_context::<Arc<ThingsStore>>();
    let prefix = layout
        .checklist_ids
        .get(id)
        .or_else(|| store.short_ids.get(id))?;

    Some((layout.id_width, prefix.clone()))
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
