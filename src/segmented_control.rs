//! [`SegmentedControl`]: the system's segmented control, iOS's.

use nsh_core::{
    JsonValue,
    element::{NativeEvent, native},
    platform::Os,
    prelude::*,
};

use crate::{SEGMENTED_CONTROL_COMPONENT, SET_VALUE};

/// One segment of a [`SegmentedControl`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct SegmentedControlItem {
    /// What choosing it sets the value to (`value`, `onChange`): unique
    /// among the items.
    pub value: SharedString,
    /// Its title: what the segment shows and what VoiceOver says (with an
    /// icon, only what VoiceOver says).
    pub title: SharedString,
    /// Its icon, an SF Symbol's name (`"sun.max"`), shown in place of the
    /// title.
    #[prop(skip_none)]
    pub icon: Option<SharedString>,
    /// The user cannot choose it (default false): the system dims it.
    #[prop(default)]
    pub disabled: bool,
}

impl SegmentedControlItem {
    /// A segment of `value`, titled `title`, with no icon.
    pub fn new(value: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            title: title.into(),
            ..Self::default()
        }
    }

    /// Its icon, an SF Symbol's name ([`SegmentedControlItem::icon`]).
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.icon = Some(name.into());
        self
    }

    /// Whether the user cannot choose it
    /// ([`SegmentedControlItem::disabled`]).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// The props of [`SegmentedControl`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SegmentedControlProps {
    /// The segments, in order.
    #[prop(default)]
    pub items: Prop<Vec<SegmentedControlItem>>,
    /// The selected segment's `value`; `null` (the default), or a value no
    /// segment has, selects none. The app owns it: the user's choice is
    /// reported with `onChange`.
    pub value: Prop<Option<SharedString>>,
    /// No segment can be chosen (default false): the system dims the
    /// control and VoiceOver says it is dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`SegmentedControl`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SegmentedControlEvent {
    /// The user chose another segment: its value. The control shows the
    /// choice at once, as the system's does; the app sets `value`, and a
    /// value the app keeps moves the selection back.
    #[args(value)]
    Change(SharedString),
}

/// The system's segmented control: a `UISegmentedControl` on iOS (Liquid
/// Glass on iOS 26 and later, the system's earlier look before), in the
/// system's look, behavior, VoiceOver and keyboard focus. The app gives
/// the segments (`items`), says which is selected (`value`), hears
/// the user's choice (`onChange`) and places the control with its `class`
/// and `style`; its size is the system's where the style leaves it open (a
/// width the style gives is shared by the segments). New `items` change
/// the segments in place, and the selection stays with `value`. Other
/// platforms have no such control, nor does a terminal: there it takes no
/// room and shows nothing, and the app shows its choice with `nsh/base`'s
/// `ToggleGroup` or `RadioGroup`.
#[component]
pub fn SegmentedControl(
    props: SegmentedControlProps,
    cx: Scope<SegmentedControlEvent>,
) -> impl IntoElement {
    if !crate::system_draws(&[Os::Ios]) {
        return view().hidden().into_element();
    }
    let items = props.items;
    // The system's control knows its segments by index. As in `Switch`, a
    // choice the app turned down is undone with a command once it answered:
    // an unchanged `selectedIndex` is not sent again.
    let handle = element_ref();
    native(SEGMENTED_CONTROL_COMPONENT)
        .element_ref(&handle)
        .prop("items", move || items.with(|items| segments_json(items)))
        .prop("selectedIndex", move || {
            let value = props.value.get();
            items.with(|items| index_json(items, value.as_ref()))
        })
        .prop("disabled", move || JsonValue::Bool(props.disabled.get()))
        .on_native_event(move |event: &NativeEvent| {
            if &*event.name == "change"
                && let Some(index) = event.data.as_u64()
                && let Some(chosen) = items
                    .get_untracked()
                    .get(index as usize)
                    .map(|item| item.value.clone())
            {
                cx.emit(SegmentedControlEvent::Change(chosen.clone()));
                after_answer(move || {
                    let value = props.value.get_untracked();
                    if value.as_ref() != Some(&chosen) {
                        let index = index_json(&items.get_untracked(), value.as_ref());
                        handle.command(SET_VALUE, index);
                    }
                });
            }
        })
        .into_element()
}

/// The index of the segment of `value` as the platform reads it: `null`
/// where no segment has it.
fn index_json(items: &[SegmentedControlItem], value: Option<&SharedString>) -> JsonValue {
    value
        .and_then(|value| items.iter().position(|item| item.value == *value))
        .map_or(JsonValue::Null, JsonValue::from)
}

/// The segments as the platform reads them: `[{ title, icon?, disabled? }]`.
fn segments_json(items: &[SegmentedControlItem]) -> JsonValue {
    items
        .iter()
        .map(|item| {
            let mut segment = serde_json::Map::new();
            segment.insert("title".into(), item.title.as_ref().into());
            if let Some(icon) = &item.icon {
                segment.insert("icon".into(), icon.as_ref().into());
            }
            if item.disabled {
                segment.insert("disabled".into(), true.into());
            }
            JsonValue::Object(segment)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{SegmentedControlItem, index_json, segments_json};

    #[test]
    fn segments_reach_the_platform_as_titles_icons_and_disabled() {
        let segments = [
            SegmentedControlItem::new("light", "Light").icon("sun.max"),
            SegmentedControlItem::new("dark", "Dark").disabled(true),
        ];
        assert_eq!(
            segments_json(&segments),
            json!([
                { "title": "Light", "icon": "sun.max" },
                { "title": "Dark", "disabled": true },
            ])
        );
    }

    #[test]
    fn a_value_reaches_the_platform_as_its_segments_index() {
        let segments = [
            SegmentedControlItem::new("light", "Light"),
            SegmentedControlItem::new("dark", "Dark"),
        ];
        assert_eq!(index_json(&segments, Some(&"dark".into())), json!(1));
        assert_eq!(index_json(&segments, Some(&"sepia".into())), json!(null));
        assert_eq!(index_json(&segments, None), json!(null));
    }
}
