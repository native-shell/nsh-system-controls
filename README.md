# nsh-system-controls

[![crates.io](https://img.shields.io/crates/v/nsh-system-controls.svg)](https://crates.io/crates/nsh-system-controls)

The system's own segmented control, switch and date and time picker for [Native Shell (NSH)](https://github.com/longbridge/nsh) apps, as an [nshm](https://longbridge.github.io/nsh/docs/nshm).

Each control is the platform's own: UIKit's on iOS, the framework's on Android, with the system's look, motion, haptics and screen reader support. Your app keeps the value and sets it again from `onChange`. You place the control with `class` and `style`; where they leave its size open, it takes the system's.

**Do you need this package?** `nsh/base` already has these controls for every platform, in your app's own look: `Switch`, `ToggleGroup`, `RadioGroup`, `DatePicker` and `TimeField`. Start with those. Add this package when a screen should use exactly the system's control on iOS or Android.

## What users see

| Control | iOS and Mac Catalyst | Android | macOS, Windows, Linux, web |
|---|---|---|---|
| `SegmentedControl` | `UISegmentedControl` (Liquid Glass on iOS 26 and later) | - | - |
| `Switch` | `UISwitch` (Liquid Glass on iOS 26 and later) | The framework's switch drawn as Material 3's | - |
| `DateTimePicker` | `UIDatePicker`, compact style | The value in a field that opens the system's date or time dialog | - |

Where a platform has no such control (`-`), the element takes no room and shows nothing. So it does in a terminal, iOS's or Android's (Termux) included, where the system does not draw the app. Show `nsh/base`'s control there instead (see below).

## Install

```sh
nsh add nsh-system-controls
```

This installs the newest release from [crates.io](https://crates.io/crates/nsh-system-controls); `nsh add nsh-system-controls@0.4` picks a version, and `nsh add github:native-shell/nsh-system-controls` takes the default branch from GitHub instead.

It needs NSH 0.12. NSH 0.10 and 0.11 have no release of their own; nsh-system-controls 0.3 works with NSH 0.9, and 0.2 with NSH 0.8. There is nothing to set up in `nsh.json`: the app that `nsh` builds registers the controls, and on Android it packages their Java classes too.

## Use from TSX

```tsx
import { signal, View } from "nsh";
import { DateTimePicker, SegmentedControl, Switch } from "nsh-system-controls";

export function Settings() {
  const appearance = signal("light");
  const wifi = signal(true);
  const at = signal("2026-11-17T09:30");

  return (
    <View class="gap-4 p-4">
      <SegmentedControl
        items={[
          { value: "light", title: "Light", icon: "sun.max" },
          { value: "dark", title: "Dark", icon: "moon" },
        ]}
        value={appearance()}
        onChange={({ value }) => appearance.set(value)}
      />
      <Switch accessibilityLabel="Wi-Fi" checked={wifi()} onChange={({ checked }) => wifi.set(checked)} />
      <DateTimePicker
        mode="dateTime"
        value={at()}
        min="2026-11-17T00:00"
        minuteInterval={5}
        accessibilityLabel="Reminder"
        onChange={({ value }) => at.set(value)}
      />
    </View>
  );
}
```

### On the other platforms

On the desktops, the web and in a terminal these elements show nothing, so pick the control by platform. The value and `onChange` stay the same:

```tsx
import { platform, signal } from "nsh";
import { Switch as BaseSwitch } from "nsh/base";
import { Switch } from "nsh-system-controls";

const hasSystemSwitch =
  (platform.os === "ios" || platform.os === "android") && platform.idiom !== "terminal";

export function WifiSwitch() {
  const wifi = signal(true);
  const onChange = ({ checked }: { checked: boolean }) => wifi.set(checked);

  return hasSystemSwitch ? (
    <Switch accessibilityLabel="Wi-Fi" checked={wifi()} onChange={onChange} />
  ) : (
    <BaseSwitch
      accessibilityLabel="Wi-Fi"
      checked={wifi()}
      onChange={onChange}
      trackClass="w-11 rounded-full bg-muted p-0.5 transition-colors checked:bg-primary"
      thumbClass="size-5 rounded-full bg-background shadow-sm transition-transform checked:translate-x-5"
    />
  );
}
```

The types are exported too:

```ts
import type {
  DateTimePickerMode,
  DateTimePickerProps,
  SegmentedControlItem,
  SegmentedControlProps,
  SwitchProps,
} from "nsh-system-controls";
```

## Use from Rust

```rust
use nsh_core::prelude::*;
use nsh_system_controls::{
    DateTimePickerMode, DateTimePickerValue, SegmentedControlItem, date_time_picker,
    segmented_control, switch,
};

#[component]
pub fn Settings() -> impl IntoElement {
    let appearance = signal(SharedString::from("light"));
    let wifi = signal(true);
    let at = signal(DateTimePickerValue::parse("2026-11-17T09:30").unwrap());
    view()
        .child(
            segmented_control()
                .items(vec![
                    SegmentedControlItem::new("light", "Light").icon("sun.max"),
                    SegmentedControlItem::new("dark", "Dark").icon("moon"),
                ])
                .value(move || Some(appearance.get()))
                .on_change(move |value: &SharedString| appearance.set(value.clone())),
        )
        .child(
            switch()
                .accessibility_label(Some("Wi-Fi".into()))
                .checked(move || wifi.get())
                .on_change(move |checked: &bool| wifi.set(*checked)),
        )
        .child(
            date_time_picker()
                .mode(DateTimePickerMode::DateTime)
                .value(move || Some(at.get()))
                .minute_interval(5)
                .on_change(move |value: &DateTimePickerValue| at.set(*value)),
        )
}
```

`DateTimePickerValue` is made from `chrono`'s `NaiveDate`, `NaiveTime` and `NaiveDateTime` (`.into()`), or parsed from an ISO string.

## SegmentedControl

Picks one of a few options in place. iOS only.

| Prop | Rust | Type | Default | Description |
|---|---|---|---|---|
| `items` | `.items(..)` | `SegmentedControlItem[]` | `[]` | The segments, in order. |
| `value` | `.value(..)` | `string \| null` | `null` | The selected segment's `value`; `null`, or a value no segment has, selects none. |
| `disabled` | `.disabled(..)` | `boolean` | `false` | No segment can be chosen: the system dims the control. |
| `onChange` | `.on_change(\|value: &SharedString\| ..)` | `({ value }) => void` | | The user chose another segment: its `value`. The control shows the choice at once; the app sets `value`. |

`items`, `value` and `onChange` are named as those of `nsh/base`'s `Select`, so an app that shows a `Select` on the other platforms needs no index adapter (a `Select` with a clear button also reports `null`). A value the app keeps (it turns the choice down) moves the selection back.

A `SegmentedControlItem` has a `value` (what choosing it sets the value to, unique among the items), a `title` (what the segment shows and what VoiceOver says), an optional `icon` (an [SF Symbol](https://developer.apple.com/sf-symbols/) shown in place of the title) and `disabled`. In Rust: `SegmentedControlItem::new(value, title).icon(name).disabled(true)`.

New `items` change the segments in place: the same number of segments keeps the control as it is, so a renamed or disabled segment does not flash, and the selection stays with its `value` as segments move. A width the style gives is shared by the segments.

## Switch

Turns one setting on or off. iOS and Android.

| Prop | Rust | Type | Default | Description |
|---|---|---|---|---|
| `checked` | `.checked(..)` | `boolean` | `false` | On or off. |
| `disabled` | `.disabled(..)` | `boolean` | `false` | It cannot be flipped: the system dims it. |
| `accessibilityLabel` | `.accessibility_label(..)` | `string` | none | What screen readers say with its state: the setting it turns on. |
| `onChange` | `.on_change(\|checked: &bool\| ..)` | `({ checked }) => void` | | The user flipped the switch: the value it asks for. The switch moves at once; the app sets `checked`. |

A value the app keeps (it turns the flip down) moves the switch back. It is on in its style's `accentColor` (`accent-*`), else in the theme's `primary`, else in the system's color. On Android it follows the app's light or dark appearance, in the system's dynamic colors on Android 12 and later (Material's baseline colors before).

## DateTimePicker

Sets a day, a time of day or both. iOS and Android.

| Prop | Rust | Type | Default | Description |
|---|---|---|---|---|
| `mode` | `.mode(..)` | `"date" \| "time" \| "dateTime"` | `"date"` | What it picks. |
| `value` | `.value(..)` | `string \| null` | `null` | The value shown, in the mode's form; `null` shows the present. |
| `min` | `.min(..)` | `string \| null` | `null` | The earliest value the user can pick. |
| `max` | `.max(..)` | `string \| null` | `null` | The latest value the user can pick. |
| `minuteInterval` | `.minute_interval(..)` | `number` | `1` | The minutes offered are this many apart: 1 to 30, a divisor of 60. Other numbers log a warning and step by 1. |
| `disabled` | `.disabled(..)` | `boolean` | `false` | It cannot be changed: the system dims it. |
| `accessibilityLabel` | `.accessibility_label(..)` | `string` | none | What screen readers say with its value: what it sets. |
| `onChange` | `.on_change(\|value: &DateTimePickerValue\| ..)` | `({ value }) => void` | | The user picked a value, in the mode's form. The picker shows it at once; the app sets `value`. |

Values are ISO strings in the mode's form, as HTML's date and time inputs take them: `"2026-11-17"` for `date`, `"09:30"` for `time`, `"2026-11-17T09:30"` for `dateTime`. They are wall-clock times: the picker shows them as they are, and the app ties them to the time zone it means. A value, `min` or `max` in another mode's form is left out with a warning.

- **iOS**: with `dateTime` the day and the time are two capsules. The calendar and the time wheels are the system's, in the user's calendar and 12- or 24-hour clock. Where your app's text is in another language than the user's (one `setLocale` picks, or the one your translations have), the words, date formats and first day of the week are that language's; otherwise everything is the user's own locale, with their region settings.
- **Android**: the value shows in the formats of the app's language (including one `setLocale` picks) and the user's 12- or 24-hour clock, in a field per part; a press opens the system's date or time dialog in the same language. The time dialog offers every minute: a pick between two steps of `minuteInterval` takes the step before it, and a pick past `min` or `max` takes the bound.

## Good to know

- **The controls are registered by the apps `nsh` builds** (`nsh run`, `nsh package`). A native app that embeds NSH views in a build of its own registers its native components itself, so these controls show nothing there.
- **The date pickers follow your app's language** (`setLocale`, your translations), on iOS and Android alike, and keep the user's 12- or 24-hour clock. On iOS a picker whose language is already the user's stays in the user's own locale, region settings included.

## Moving to 0.4

`SegmentedControl` takes the selected segment by its `value`, as `nsh/base`'s `Select` does, instead of its index:

```diff
-<SegmentedControl items={[{ title: "Light" }, { title: "Dark" }]} selectedIndex={index()} onChange={({ index: next }) => index.set(next)} />
+<SegmentedControl items={[{ value: "light", title: "Light" }, { value: "dark", title: "Dark" }]} value={value()} onChange={({ value: next }) => value.set(next)} />
```

In Rust, `SegmentedControlItem::new(title)` is `SegmentedControlItem::new(value, title)`, `.selected_index(index)` is `.value(Some(value))` and `on_change` gets a `&SharedString`. Without a `value` no segment is selected (it was the first).

## Moving from NSH core

NSH up to 0.7 had these controls built in, in `nsh/mobile` (TSX) and `nsh_core::mobile` (Rust). They have moved here; the props, events and types are the same, but for `SegmentedControl`'s (see [Moving to 0.4](#moving-to-04)). To move:

1. `nsh add nsh-system-controls`.
2. Change the imports:

```diff
-import { DateTimePicker, SegmentedControl, Switch } from "nsh/mobile";
+import { DateTimePicker, SegmentedControl, Switch } from "nsh-system-controls";
```

```diff
-use nsh_core::mobile::{DateTimePickerValue, SegmentedControlItem, date_time_picker, segmented_control, switch};
+use nsh_system_controls::{DateTimePickerValue, SegmentedControlItem, date_time_picker, segmented_control, switch};
```

The rest of `nsh/mobile` (`TabBar`, `Haptics`, `AppSettings`, `BackHandler`, `InputAccessoryView`, `isAvailable`) stays in NSH.

The native components are named `nsh-system-controls/segmented-control`, `nsh-system-controls/switch` and `nsh-system-controls/date-time-picker` (`SEGMENTED_CONTROL_COMPONENT` and the others in Rust); names under `nsh/` are NSH's own.

## Developing

`cargo test` runs the controls headless: what each element sends its native component and how the user's choices come back. Check the platform code on its targets with `cargo clippy --all-targets --target aarch64-apple-ios` and `--target aarch64-linux-android`.

The Android controls are Java (`android/java`), packaged from `android/nsh-system-controls.jar`. After changing the Java, run `android/build.sh` (a JDK 17 or later and the Android SDK's platform `android-35`) and commit the jar with the sources; CI checks that they match.

## License

Apache-2.0, as NSH.
