// Copyright (C) 2026 Nils Asmussen
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod alarm_input;
mod calendar_selector;
mod calendar_toggle;
mod color_dot;
mod date_input;
mod date_picker;
pub(crate) mod dropdown;
mod entry_completion;
mod month_picker;
mod personal_reminder_input;
pub(crate) mod radio_group;
mod segmented_control;
mod time_input;
mod time_picker;
pub(crate) mod timezone;

pub(crate) use alarm_input::AlarmInput;
pub(crate) use calendar_selector::CalendarSelector;
pub(crate) use calendar_toggle::CalendarToggle;
pub(crate) use color_dot::ColorDot;
pub(crate) use date_input::DateInput;
pub(crate) use date_picker::DatePicker;
pub(crate) use entry_completion::EntryCompletion;
pub(crate) use month_picker::MonthPicker;
pub(crate) use personal_reminder_input::PersonalReminderInput;
pub(crate) use segmented_control::SegmentedControl;
pub(crate) use time_input::TimeInput;
pub(crate) use time_picker::TimePicker;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

#[cfg(test)]
fn present_and_wait_for_active(window: &gtk::Window, child: &impl gtk::prelude::IsA<gtk::Widget>) {
    use std::time::{Duration, Instant};

    use gtk::prelude::*;

    window.present();
    // Focus and the first layout can arrive after the GLib event queue first empties.
    let context = gtk::glib::MainContext::default();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !window.is_active() || !child.is_mapped() || child.width() <= 0 || child.height() <= 0 {
        assert!(
            Instant::now() < deadline,
            "test window did not become active and lay out its child"
        );
        if !context.iteration(false) {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}
