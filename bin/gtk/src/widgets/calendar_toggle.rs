// Copyright (C) 2026 Nils Asmussen
//
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::{gdk, prelude::*};

use super::color_dot::draw_circle;

const INACTIVE_COLOR: gdk::RGBA = gdk::RGBA::new(0.65, 0.65, 0.65, 1.0);

/// A calendar visibility toggle with an optional contrasting error mark.
pub(crate) struct CalendarToggle {
    pub widget: gtk::ToggleButton,
    warning: gtk::DrawingArea,
}

impl CalendarToggle {
    pub fn new(name: &str, background: &str, size: i32) -> Self {
        let builder = gtk::Builder::from_resource(resource_path!("widgets/calendar_toggle.ui"));
        let widget: gtk::ToggleButton = builder.object("calendar_toggle").expect("calendar toggle");
        let warning: gtk::DrawingArea = builder.object("warning").expect("calendar warning");
        let dot: gtk::DrawingArea = builder.object("dot").expect("calendar dot");
        dot.set_size_request(size, size);
        widget.set_tooltip_text(Some(name));
        widget.update_property(&[gtk::accessible::Property::Label(name)]);

        let background = background.parse().unwrap_or(gdk::RGBA::TRANSPARENT);
        let weak_button = widget.downgrade();
        dot.set_draw_func(move |_, cr, width, height| {
            let Some(button) = weak_button.upgrade() else {
                return;
            };
            let hovered = button.state_flags().contains(gtk::StateFlags::PRELIGHT);
            let color = if button.is_active() || hovered {
                background
            } else {
                INACTIVE_COLOR
            };
            draw_circle(cr, width, height, color, hovered);
        });

        let calendar_mark = sync_error_color(background);
        let inactive_mark = sync_error_color(INACTIVE_COLOR);
        let weak_button = widget.downgrade();
        warning.set_draw_func(move |_, cr, width, height| {
            let Some(button) = weak_button.upgrade() else {
                return;
            };
            let hovered = button.state_flags().contains(gtk::StateFlags::PRELIGHT);
            let color = if button.is_active() || hovered {
                calendar_mark
            } else {
                inactive_mark
            };
            cr.set_source_rgb(
                color.red().into(),
                color.green().into(),
                color.blue().into(),
            );
            let x = f64::from(width) / 2.0;
            let y = f64::from(height) / 2.0;
            cr.rectangle(x - 1.0, y - 6.0, 2.0, 8.0);
            cr.rectangle(x - 1.0, y + 4.0, 2.0, 2.0);
            let _ = cr.fill();
        });

        let weak_dot = dot.downgrade();
        let weak_warning = warning.downgrade();
        widget.connect_state_flags_changed(move |_, _| {
            if let Some(dot) = weak_dot.upgrade() {
                dot.queue_draw();
            }
            if let Some(warning) = weak_warning.upgrade() {
                warning.queue_draw();
            }
        });
        Self { widget, warning }
    }

    pub fn update(&self, name: &str, active: bool, error: Option<&str>) {
        self.widget.set_active(active);
        self.widget
            .update_property(&[gtk::accessible::Property::Label(name)]);
        let tooltip = error.map_or_else(|| name.to_owned(), |error| format!("{name}\n{error}"));
        self.widget.set_tooltip_text(Some(&tooltip));
        self.warning.set_visible(error.is_some());
    }
}

/// Chooses a contrasting foreground, preferring white on darker mid-tone circles.
fn sync_error_color(background: gdk::RGBA) -> gdk::RGBA {
    let linear = |channel: f32| {
        let channel = f64::from(channel);
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * linear(background.red())
        + 0.7152 * linear(background.green())
        + 0.0722 * linear(background.blue());
    // Favor white beyond the equal-contrast point so saturated reds also use a light mark.
    if luminance < 0.3 {
        gdk::RGBA::WHITE
    } else {
        gdk::RGBA::BLACK
    }
}

#[cfg(test)]
mod tests {
    use super::{INACTIVE_COLOR, sync_error_color};
    use gtk::gdk;

    #[test]
    fn error_mark_contrasts_with_calendar_colors_and_inactive_gray() {
        for background in ["#000000", "#0000ff", "#333333", "#ff0000", "#ed3346"] {
            assert_eq!(
                sync_error_color(background.parse().unwrap()),
                gdk::RGBA::WHITE
            );
        }
        for background in ["#ffffff", "#ffff00", "#bbbbbb"] {
            assert_eq!(
                sync_error_color(background.parse().unwrap()),
                gdk::RGBA::BLACK
            );
        }
        assert_eq!(sync_error_color(INACTIVE_COLOR), gdk::RGBA::BLACK);
    }
}
