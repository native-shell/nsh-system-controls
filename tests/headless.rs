//! The controls run headless in an engine with a Rust root: what each
//! element sends its native component, the user's choices coming back as
//! the component's events, and where the controls take no room.

use std::{
    sync::mpsc::{Receiver, Sender, channel},
    time::Duration,
};

use nsh_core::{
    ApproxTextEngine, Command, EventKind, EventPayload, MountBatch, MountItem,
    element::{Root, declarations},
    geometry::Size,
    platform::{Appearance, Idiom, Locale, Os, is_reserved_component},
    prelude::*,
};
use nsh_engine::{Engine, EngineConfig, Environment, MountSink};
use nsh_system_controls::{
    DATE_TIME_PICKER_COMPONENT, DateTimePickerMode, DateTimePickerValue,
    SEGMENTED_CONTROL_COMPONENT, SWITCH_COMPONENT, SegmentedControlItem, date_time_picker,
    segmented_control, switch,
};
use serde_json::{Value, json};

struct ChannelSink(Sender<MountBatch>);

impl MountSink for ChannelSink {
    fn submit(&self, batch: MountBatch) {
        let _ = self.0.send(batch);
    }
}

/// Runs `root` on a phone of `os`.
fn start(root: Root, os: Os) -> (Engine, Receiver<MountBatch>) {
    start_in(
        root,
        Environment {
            os,
            ..Environment::default()
        },
    )
}

/// Runs `root` in `environment`.
fn start_in(root: Root, environment: Environment) -> (Engine, Receiver<MountBatch>) {
    let (tx, rx) = channel();
    let config = EngineConfig {
        environment,
        ..EngineConfig::new(root)
    };
    let engine = Engine::start(config, || ApproxTextEngine, ChannelSink(tx)).unwrap();
    (engine, rx)
}

/// The batches until `done` holds for one (or nothing came for 500ms).
fn until(rx: &Receiver<MountBatch>, mut done: impl FnMut(&MountBatch) -> bool) -> Vec<MountBatch> {
    let mut batches = Vec::new();
    while let Ok(batch) = rx.recv_timeout(Duration::from_millis(500)) {
        let stop = done(&batch);
        batches.push(batch);
        if stop {
            break;
        }
    }
    batches
}

/// Whether `batch` shows the text `wanted`.
fn shows(batch: &MountBatch, wanted: &str) -> bool {
    batch
        .items
        .iter()
        .any(|item| matches!(item, MountItem::Text { text, .. } if text.text == wanted))
}

/// The ids of `component` mounted in `batches`, in order.
fn components(batches: &[MountBatch], component: &str) -> Vec<u32> {
    batches
        .iter()
        .flat_map(|batch| &batch.items)
        .filter_map(|item| match item {
            MountItem::Component { id, name } if &**name == component => Some(*id),
            _ => None,
        })
        .collect()
}

/// The value the prop `key` of element `id` last took in `batches`.
fn component_prop(batches: &[MountBatch], id: u32, key: &str) -> Option<Value> {
    batches
        .iter()
        .flat_map(|batch| &batch.items)
        .filter_map(|item| match item {
            MountItem::ComponentProps { id: c, props } if *c == id => Some(props),
            _ => None,
        })
        .flatten()
        .rfind(|(name, _)| &**name == key)
        .and_then(|(_, value)| value.clone())
}

/// The native commands element `id` got in `batches`, in order.
fn native_commands(batches: &[MountBatch], id: u32) -> Vec<(String, Value)> {
    batches
        .iter()
        .flat_map(|batch| &batch.items)
        .filter_map(|item| match item {
            MountItem::Command {
                id: c,
                command: Command::Native { name, args },
            } if *c == id => Some((name.to_string(), args.clone())),
            _ => None,
        })
        .collect()
}

/// Whether any of `batches` sets the prop `key` of element `id`.
fn sets_prop(batches: &[MountBatch], id: u32, key: &str) -> bool {
    batches
        .iter()
        .flat_map(|batch| &batch.items)
        .any(|item| match item {
            MountItem::ComponentProps { id: c, props } => {
                *c == id && props.iter().any(|(name, _)| &**name == key)
            }
            _ => false,
        })
}

/// The user's action on native component `id`: its event `name`.
fn native_event(engine: &Engine, id: u32, name: &str, data: Value) {
    engine.control().dispatch_event(
        id,
        EventKind::NativeEvent,
        EventPayload::Native {
            name: name.into(),
            data,
        },
    );
}

// --- SegmentedControl --------------------------------------------------------

#[component]
fn Segments() -> impl IntoElement {
    let selected = signal(SharedString::from("light"));
    let items = signal(vec![
        SegmentedControlItem::new("light", "Light").icon("sun.max"),
        SegmentedControlItem::new("dark", "Dark"),
    ]);
    view()
        .child(
            segmented_control()
                .items(move || items.get())
                .value(move || Some(selected.get()))
                .on_change(move |value: &SharedString| {
                    selected.set(value.clone());
                    items.set(vec![
                        SegmentedControlItem::new("light", "Light").icon("sun.max"),
                        SegmentedControlItem::new("dark", "Dark").disabled(true),
                    ]);
                }),
        )
        .child(text(move || format!("Selected: {}", selected.get())))
}

/// The segmented control is the system's on iOS: its segments and
/// selection (the index of the value's segment) reach it, the user's choice
/// comes back as `onChange` with the segment's value and the app's new
/// props reach the same control. A choice the app took sends no command.
#[test]
fn the_segmented_control_is_the_systems_on_ios_and_reports_the_choice() {
    let (engine, rx) = start(Root::of::<Segments>(), Os::Ios);
    let initial = until(&rx, |batch| shows(batch, "Selected: light"));
    let control = components(&initial, SEGMENTED_CONTROL_COMPONENT)[0];
    assert_eq!(
        component_prop(&initial, control, "items"),
        Some(json!([{ "title": "Light", "icon": "sun.max" }, { "title": "Dark" }]))
    );
    assert_eq!(
        component_prop(&initial, control, "selectedIndex"),
        Some(json!(0))
    );
    assert_eq!(
        component_prop(&initial, control, "disabled"),
        Some(json!(false))
    );
    native_event(&engine, control, "change", json!(1));
    let updates = until(&rx, |batch| shows(batch, "Selected: dark"));
    assert_eq!(
        component_prop(&updates, control, "selectedIndex"),
        Some(json!(1))
    );
    assert_eq!(
        component_prop(&updates, control, "items"),
        Some(json!([
            { "title": "Light", "icon": "sun.max" },
            { "title": "Dark", "disabled": true },
        ]))
    );
    let rest = until(&rx, |_| false);
    for batches in [&initial, &updates, &rest] {
        assert!(native_commands(batches, control).is_empty());
    }
}

#[component]
fn KeptSegments() -> impl IntoElement {
    let chosen = signal(SharedString::from("none"));
    let items = || {
        vec![
            SegmentedControlItem::new("light", "Light"),
            SegmentedControlItem::new("dark", "Dark"),
        ]
    };
    view()
        .child(
            segmented_control()
                .items(items())
                .value(Some("light".into()))
                .on_change(move |value: &SharedString| chosen.set(value.clone())),
        )
        // No value: none is selected.
        .child(segmented_control().items(items()).disabled(true))
        .child(text(move || format!("Asked for: {}", chosen.get())))
}

/// A choice the app turns down is undone with the `setValue` command once
/// the app has answered: the unchanged index is not sent again as a prop.
#[test]
fn a_choice_the_app_turns_down_moves_the_selection_back() {
    let (engine, rx) = start(Root::of::<KeptSegments>(), Os::Ios);
    let initial = until(&rx, |batch| shows(batch, "Asked for: none"));
    let by_disabled = |disabled: bool| {
        components(&initial, SEGMENTED_CONTROL_COMPONENT)
            .into_iter()
            .find(|&id| component_prop(&initial, id, "disabled") == Some(json!(disabled)))
            .unwrap()
    };
    let (control, unset) = (by_disabled(false), by_disabled(true));
    assert_eq!(
        component_prop(&initial, control, "selectedIndex"),
        Some(json!(0))
    );
    assert_eq!(
        component_prop(&initial, unset, "selectedIndex"),
        Some(json!(null))
    );
    native_event(&engine, control, "change", json!(1));
    let updates = until(&rx, |_| false);
    assert!(updates.iter().any(|batch| shows(batch, "Asked for: dark")));
    assert_eq!(
        native_commands(&updates, control),
        [("setValue".to_owned(), json!(0))]
    );
    assert!(!sets_prop(&updates, control, "selectedIndex"));
    // No segment has the index: nothing is reported.
    native_event(&engine, control, "change", json!(5));
    assert!(native_commands(&until(&rx, |_| false), control).is_empty());
}

#[component]
fn MovedSegments() -> impl IntoElement {
    let reversed = signal(false);
    spawn(async move { reversed.set(true) });
    view()
        .child(
            segmented_control()
                .items(move || {
                    let mut items = vec![
                        SegmentedControlItem::new("light", "Light"),
                        SegmentedControlItem::new("dark", "Dark"),
                    ];
                    if reversed.get() {
                        items.reverse();
                    }
                    items
                })
                .value(Some("light".into())),
        )
        .child(text(move || format!("Reversed: {}", reversed.get())))
}

/// The selection stays with the value's segment as the segments move.
#[test]
fn the_selection_follows_its_segment() {
    let (_engine, rx) = start(Root::of::<MovedSegments>(), Os::Ios);
    let batches = until(&rx, |batch| shows(batch, "Reversed: true"));
    let control = components(&batches, SEGMENTED_CONTROL_COMPONENT)[0];
    assert_eq!(
        component_prop(&batches, control, "selectedIndex"),
        Some(json!(1))
    );
}

/// Elsewhere the segmented control takes no room and makes no component.
#[test]
fn the_segmented_control_shows_nothing_off_ios() {
    for os in [Os::Android, Os::MacOs, Os::Web] {
        let (_engine, rx) = start(Root::of::<Segments>(), os);
        let batches = until(&rx, |batch| shows(batch, "Selected: light"));
        assert!(
            components(&batches, SEGMENTED_CONTROL_COMPONENT).is_empty(),
            "{os:?}"
        );
    }
}

// --- Switch ------------------------------------------------------------------

#[component]
fn Switches() -> impl IntoElement {
    let on = signal(false);
    let locked = signal(false);
    view()
        .child(
            switch()
                .checked(move || on.get())
                .accessibility_label(Some("Notifications".into()))
                .on_change(move |checked: &bool| on.set(*checked)),
        )
        .child(
            switch()
                .checked(move || locked.get())
                .disabled(true)
                .accessibility_label(Some("Locked".into()))
                .on_change(|_: &bool| {}),
        )
        .child(text(move || format!("On: {}", on.get())))
}

/// The switch is the system's on iOS and Android: its value, `disabled`
/// and label reach it, the user's flip comes back as `onChange` and the
/// app's new value reaches the same switch. The value is one prop; a flip
/// the app turned down is undone with the `setValue` command once the app
/// has answered, and a flip it took sends no command.
#[test]
fn the_switch_is_the_systems_on_mobile_and_follows_the_app() {
    for os in [Os::Ios, Os::Android] {
        let (engine, rx) = start(Root::of::<Switches>(), os);
        let initial = until(&rx, |batch| shows(batch, "On: false"));
        let ids = components(&initial, SWITCH_COMPONENT);
        assert_eq!(ids.len(), 2, "two switches on {os:?}");
        // Each switch by its label: the mount order is not the tree's.
        let by_label = |label: &str| {
            *ids.iter()
                .find(|&&id| {
                    component_prop(&initial, id, "accessibilityLabel") == Some(json!(label))
                })
                .unwrap_or_else(|| panic!("the {label} switch on {os:?}"))
        };
        let (on, locked) = (by_label("Notifications"), by_label("Locked"));
        assert_eq!(component_prop(&initial, on, "checked"), Some(json!(false)));
        assert_eq!(component_prop(&initial, on, "disabled"), Some(json!(false)));
        assert_eq!(
            component_prop(&initial, locked, "disabled"),
            Some(json!(true))
        );
        // No theme here: the system's color.
        assert_eq!(component_prop(&initial, on, "tint"), Some(json!(null)));
        // The app takes the flip: the new value, and no command.
        native_event(&engine, on, "change", json!(true));
        let updates = until(&rx, |batch| shows(batch, "On: true"));
        assert_eq!(
            component_prop(&updates, on, "checked"),
            Some(json!(true)),
            "{os:?}"
        );
        // The app turns the flip down: its value, again, as a command.
        native_event(&engine, locked, "change", json!(true));
        let kept = until(&rx, |batch| {
            !native_commands(std::slice::from_ref(batch), locked).is_empty()
        });
        assert_eq!(
            native_commands(&kept, locked),
            [("setValue".to_owned(), json!(false))],
            "{os:?}"
        );
        assert!(
            !sets_prop(&kept, locked, "checked"),
            "the kept value is not sent as a prop on {os:?}"
        );
        // Nothing else follows: the flip the app took sent no command.
        let rest = until(&rx, |_| false);
        for batches in [&initial, &updates, &kept, &rest] {
            assert!(native_commands(batches, on).is_empty(), "{os:?}");
            assert!(!sets_prop(batches, on, "revision"), "{os:?}");
            assert!(!sets_prop(batches, locked, "revision"), "{os:?}");
        }
    }
}

/// The desktops and the web have no system switch: it takes no room and
/// makes no component.
#[test]
fn the_switch_shows_nothing_off_mobile() {
    for os in [Os::MacOs, Os::Windows, Os::Linux, Os::Web] {
        let (_engine, rx) = start(Root::of::<Switches>(), os);
        let batches = until(&rx, |batch| shows(batch, "On: false"));
        assert!(components(&batches, SWITCH_COMPONENT).is_empty(), "{os:?}");
    }
}

// --- DateTimePicker ----------------------------------------------------------

#[component]
fn Pickers() -> impl IntoElement {
    let value = signal(DateTimePickerValue::parse("2026-11-17T09:30").unwrap());
    view()
        .child(
            date_time_picker()
                .mode(DateTimePickerMode::DateTime)
                .value(move || Some(value.get()))
                .min(DateTimePickerValue::parse("2026-11-01T00:00"))
                // Another mode's value: not passed on.
                .max(DateTimePickerValue::parse("18:00"))
                .minute_interval(7)
                .accessibility_label(Some("Reminder".into()))
                .on_change(move |picked: &DateTimePickerValue| value.set(*picked)),
        )
        .child(
            date_time_picker()
                .mode(DateTimePickerMode::Time)
                .value(DateTimePickerValue::parse("09:30")),
        )
        .child(text(move || format!("Picked: {}", value.get().iso())))
}

/// The date and time picker is the system's on iOS and Android: its value
/// and bounds reach it as fields, a minute step that does not divide an
/// hour and a bound of another mode are not passed on, its
/// `accessibilityLabel` reaches it (none without one), and the user's pick
/// comes back as `onChange` in the mode's form.
#[test]
fn the_date_time_picker_is_the_systems_on_mobile_and_reports_the_pick() {
    for os in [Os::Ios, Os::Android] {
        let (engine, rx) = start(Root::of::<Pickers>(), os);
        let initial = until(&rx, |batch| shows(batch, "Picked: 2026-11-17T09:30"));
        // Each picker by its mode: the mount order is not the tree's.
        let by_mode = |mode: &str| {
            components(&initial, DATE_TIME_PICKER_COMPONENT)
                .into_iter()
                .find(|&id| component_prop(&initial, id, "mode") == Some(json!(mode)))
                .unwrap_or_else(|| panic!("the {mode} picker on {os:?}"))
        };
        let (picker, unnamed) = (by_mode("dateTime"), by_mode("time"));
        assert_eq!(
            component_prop(&initial, picker, "value"),
            Some(json!({ "year": 2026, "month": 11, "day": 17, "hour": 9, "minute": 30 }))
        );
        assert_eq!(
            component_prop(&initial, picker, "min"),
            Some(json!({ "year": 2026, "month": 11, "day": 1, "hour": 0, "minute": 0 }))
        );
        assert_eq!(component_prop(&initial, picker, "max"), Some(json!(null)));
        assert_eq!(
            component_prop(&initial, picker, "minuteInterval"),
            Some(json!(1))
        );
        assert_eq!(
            component_prop(&initial, picker, "accessibilityLabel"),
            Some(json!("Reminder")),
            "{os:?}"
        );
        assert_eq!(
            component_prop(&initial, unnamed, "accessibilityLabel"),
            Some(json!(null)),
            "{os:?}"
        );
        assert_eq!(
            component_prop(&initial, unnamed, "value"),
            Some(json!({ "hour": 9, "minute": 30 }))
        );
        native_event(
            &engine,
            picker,
            "change",
            json!({ "year": 2026, "month": 12, "day": 1, "hour": 18, "minute": 45 }),
        );
        let updates = until(&rx, |batch| shows(batch, "Picked: 2026-12-01T18:45"));
        assert_eq!(
            component_prop(&updates, picker, "value"),
            Some(json!({ "year": 2026, "month": 12, "day": 1, "hour": 18, "minute": 45 })),
            "{os:?}"
        );
    }
}

/// The desktops and the web have no system date picker: it takes no room
/// and makes no component.
#[test]
fn the_date_time_picker_shows_nothing_off_mobile() {
    for os in [Os::MacOs, Os::Windows, Os::Linux, Os::Web] {
        let (_engine, rx) = start(Root::of::<Pickers>(), os);
        let batches = until(&rx, |batch| shows(batch, "Picked: 2026-11-17T09:30"));
        assert!(
            components(&batches, DATE_TIME_PICKER_COMPONENT).is_empty(),
            "{os:?}"
        );
    }
}

// --- In a terminal -------------------------------------------------------------

#[component]
fn Controls() -> impl IntoElement {
    view()
        .child(segmented_control().items(vec![SegmentedControlItem::new("light", "Light")]))
        .child(switch())
        .child(date_time_picker())
        .child(text("Controls"))
}

/// A terminal on iOS or Android (Termux) draws its Cells itself, with no
/// native views: the controls take no room and make no component there,
/// as on the desktops.
#[test]
fn the_controls_show_nothing_in_a_terminal() {
    for os in [Os::Ios, Os::Android] {
        let terminal = Environment {
            os,
            idiom: Idiom::Terminal,
            cell: Some(Size::new(px(8.0), px(16.0))),
            ..Environment::default()
        };
        let (_engine, rx) = start_in(Root::of::<Controls>(), terminal);
        let batches = until(&rx, |batch| shows(batch, "Controls"));
        assert!(!batches.is_empty(), "{os:?}");
        for component in [
            SEGMENTED_CONTROL_COMPONENT,
            SWITCH_COMPONENT,
            DATE_TIME_PICKER_COMPONENT,
        ] {
            assert!(
                components(&batches, component).is_empty(),
                "{component} on {os:?}"
            );
        }
    }
    // Off a terminal, the same tree makes them.
    let (_engine, rx) = start(Root::of::<Controls>(), Os::Ios);
    let batches = until(&rx, |batch| shows(batch, "Controls"));
    for component in [
        SEGMENTED_CONTROL_COMPONENT,
        SWITCH_COMPONENT,
        DATE_TIME_PICKER_COMPONENT,
    ] {
        assert_eq!(components(&batches, component).len(), 1, "{component}");
    }
}

// --- What the system's views are told -----------------------------------------

#[component]
fn InAnotherLanguage() -> impl IntoElement {
    let shown = signal(false);
    spawn(async move {
        nsh_core::i18n::set_locale(Locale::parse("de-DE"));
        shown.set(true);
    });
    view()
        .child(switch())
        .child(date_time_picker())
        .child(text(move || format!("German: {}", shown.get())))
}

/// Android's views draw Material's colors and format the value themselves,
/// so they are told the appearance shown, the app's over the system's
/// (`dark`), and the picker the language of the app's text (`locale`),
/// again as it changes. UIKit's controls take the appearance from the
/// system; its picker is told the language too, as it shows the user's
/// otherwise (it keeps the user's where the two are one language).
#[test]
fn the_controls_follow_the_apps_appearance_and_language() {
    let root = || Root::of::<InAnotherLanguage>().appearance(Appearance::Dark);
    let (_engine, rx) = start(root(), Os::Android);
    let batches = until(&rx, |batch| shows(batch, "German: true"));
    let switch = components(&batches, SWITCH_COMPONENT)[0];
    let picker = components(&batches, DATE_TIME_PICKER_COMPONENT)[0];
    assert_eq!(component_prop(&batches, switch, "dark"), Some(json!(true)));
    assert_eq!(component_prop(&batches, picker, "dark"), Some(json!(true)));
    assert_eq!(component_prop(&batches, switch, "locale"), None);
    assert_eq!(
        component_prop(&batches, picker, "locale"),
        Some(json!("de-DE"))
    );

    let (_engine, rx) = start(root(), Os::Ios);
    let batches = until(&rx, |batch| shows(batch, "German: true"));
    let switch = components(&batches, SWITCH_COMPONENT)[0];
    let picker = components(&batches, DATE_TIME_PICKER_COMPONENT)[0];
    for id in [switch, picker] {
        assert_eq!(component_prop(&batches, id, "dark"), None);
    }
    assert_eq!(component_prop(&batches, switch, "locale"), None);
    assert_eq!(
        component_prop(&batches, picker, "locale"),
        Some(json!("de-DE"))
    );
}

// --- The TSX face ------------------------------------------------------------

/// TSX imports the controls from `nsh-system-controls` with their props,
/// events and types, and their native components are the crate's own: names
/// under `nsh/` are NSH's.
#[test]
fn tsx_gets_the_controls_with_their_props_and_types() {
    let registry = nsh_system_controls::__nsh_native_module();
    let declared = declarations(&registry, &[]);
    for wanted in [
        "export declare const SegmentedControl: ((props: SegmentedControlProps) => JSX.Element);",
        "export interface SegmentedControlItem {",
        "  items?: (SegmentedControlItem)[];",
        "export declare const Switch: ((props: SwitchProps) => JSX.Element);",
        "  checked?: boolean;",
        "  accessibilityLabel?: string | null;",
        "  onChange?: (event: { checked: boolean }) => void;",
        "export declare const DateTimePicker: ((props: DateTimePickerProps) => JSX.Element);",
        "export type DateTimePickerMode = \"date\" | \"time\" | \"dateTime\";",
        "  value?: string | null;",
        "  minuteInterval?: number;",
        "  onChange?: (event: { value: string }) => void;",
    ] {
        assert!(declared.contains(wanted), "no {wanted} in\n{declared}");
    }
    // The segmented control's value is named as `nsh/base`'s `Select`'s.
    let props = declared
        .split_once("export interface SegmentedControlProps")
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map(|(props, _)| props)
        .unwrap();
    for wanted in [
        "  value?: string | null;",
        "  onChange?: (event: { value: string }) => void;",
    ] {
        assert!(props.contains(wanted), "no {wanted} in\n{props}");
    }
    for name in [
        SEGMENTED_CONTROL_COMPONENT,
        SWITCH_COMPONENT,
        DATE_TIME_PICKER_COMPONENT,
    ] {
        assert!(!is_reserved_component(name), "{name}");
    }
}
