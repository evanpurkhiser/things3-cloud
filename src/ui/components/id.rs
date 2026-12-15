use iocraft::prelude::*;

use crate::{ids::ThingsId, ui::components::tasks::TaskListContext};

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

    let context = hooks.try_use_context::<TaskListContext>()?;
    let prefix = context.id_prefixes.get(id)?;

    Some((context.id_width, prefix.clone()))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::ui::render_element_to_string;

    #[test]
    fn aligns_a_resolved_prefix_in_the_id_column() {
        let id = "A7h5eCi24RvAWKC3Hv3muf".parse::<ThingsId>().unwrap();
        let context = TaskListContext {
            id_width: 5,
            id_prefixes: HashMap::from([(id.clone(), "A7".to_string())]),
        };
        let mut row = element! {
            ContextProvider(value: Context::owned(context)) {
                Id(id: &id)
            }
        };

        assert_eq!(render_element_to_string(&mut row, true), "   A7");
    }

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
