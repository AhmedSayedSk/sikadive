//! SikaDive UI kit — the design system of the dashboard (the expanded window).
//!
//! One set of sizes and shapes, used by every section:
//!
//! - **Controls** (buttons, chips, badges) are 32 points tall with round ends. Text boxes and
//!   dropdowns take the same shape through `fields` and `text_field`.
//! - **Cards** hold grouped settings: `surface` fill, 1-point border, 12-point corner.
//!   **Wells** hold content that scrolls or fills (conversation, log, panes): the same
//!   shape on the darker `log_bg`.
//! - **Text**: title 22, body 14, control and label 13, caption 12.
//! - **Spacing** in steps of 4: 8 between controls, 10–12 between blocks.
//!
//! Colours come from `Palette`. Sections compose these parts and add no shapes of their own.
use super::*;

/// Space between neighbouring controls, in UI points.
pub(super) const GAP: f32 = 8.0;
pub(super) const CONTROL_HEIGHT: f32 = 32.0;
// SikaDive "Candy blocks": controls are pills, cards are soft blocks.
pub(super) const CONTROL_RADIUS: u8 = 16;
pub(super) const CARD_RADIUS: u8 = 18;

pub(super) const TITLE: f32 = 22.0;
pub(super) const BODY: f32 = 14.0;
pub(super) const LABEL: f32 = 13.0;
pub(super) const CAPTION: f32 = 12.0;

/// A text button, chip or badge.
pub(super) const CONTROL: ButtonSpec = ButtonSpec {
    font: LABEL,
    height: CONTROL_HEIGHT,
    min_width: 0.0,
    pad: 12.0,
    radius: CONTROL_RADIUS,
};
/// A square icon button (close, collapse, microphone, eye).
pub(super) const ICON: ButtonSpec = ButtonSpec {
    font: 17.0,
    height: CONTROL_HEIGHT,
    min_width: CONTROL_HEIGHT,
    pad: 6.0,
    radius: CONTROL_RADIUS,
};
/// The one call-to-action of a view (Connect in the rail).
#[allow(dead_code)]
pub(super) const CTA: ButtonSpec = ButtonSpec {
    font: 15.0,
    height: 40.0,
    min_width: 0.0,
    pad: 14.0,
    radius: CONTROL_RADIUS,
};

/// Width a `button` with this label and spec takes.
#[allow(dead_code)]
pub(super) fn button_width(ui: &egui::Ui, label: &str, spec: ButtonSpec) -> f32 {
    let text = ui
        .painter()
        .layout_no_wrap(
            label.to_owned(),
            FontId::proportional(spec.font),
            Color32::PLACEHOLDER,
        )
        .size()
        .x;
    (text + spec.pad * 2.0).max(spec.min_width)
}

/// A thin full-width line between blocks.
pub(super) fn divider(ui: &mut egui::Ui, p: &Palette) {
    let (line, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(line, 0.0, p.border);
}

fn container(fill: Color32, p: &Palette) -> Frame {
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(CARD_RADIUS))
        .inner_margin(Margin::symmetric(14, 10))
}

/// A card: the container for grouped settings and facts.
pub(super) fn card<R>(ui: &mut egui::Ui, p: &Palette, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    container(p.surface, p)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// A well: the container for content that scrolls or fills, at least `min_height` tall.
pub(super) fn well<R>(
    ui: &mut egui::Ui,
    p: &Palette,
    min_height: f32,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    container(p.log_bg, p)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(min_height);
            add(ui)
        })
        .inner
}

/// The small coloured heading above a group.
pub(super) fn group_label(ui: &mut egui::Ui, p: &Palette, text: &str) {
    ui.add_space(2.0);
    ui.label(
        RichText::new(text)
            .font(crate::fonts::semibold(LABEL))
            .color(p.accent),
    );
}

/// A titled card of rows.
pub(super) fn group(ui: &mut egui::Ui, p: &Palette, title: &str, rows: impl FnOnce(&mut egui::Ui)) {
    group_label(ui, p, title);
    card(ui, p, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        rows(ui);
    });
}

/// One row of a group: a name and a one-line explanation on the left, its control on the right.
pub(super) fn row(
    ui: &mut egui::Ui,
    p: &Palette,
    first: bool,
    label: &str,
    hint: &str,
    control: impl FnOnce(&mut egui::Ui),
) {
    if !first {
        divider(ui, p);
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            control(ui);
            ui.add_space(12.0);
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(label).size(BODY).color(p.text));
                ui.add(egui::Label::new(RichText::new(hint).size(CAPTION).color(p.muted)).wrap());
            });
        });
    });
    ui.add_space(8.0);
}

/// A label on the left and its value on the right, on one line.
pub(super) fn key_value(ui: &mut egui::Ui, p: &Palette, label: &str, value: &str, color: Color32) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .font(crate::fonts::semibold(CAPTION))
                .color(p.text),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(value)
                    .font(crate::fonts::semibold(CAPTION))
                    .color(color),
            );
        });
    });
}

/// A thin progress bar; `fraction` is 0–1.
pub(super) fn meter(ui: &mut egui::Ui, p: &Palette, fraction: f32, fill: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 9.0), Sense::hover());
    ui.painter().rect_filled(rect, 4.5, p.border);
    let mut done = rect;
    done.set_width((rect.width() * fraction.clamp(0.0, 1.0)).max(9.0));
    ui.painter().rect_filled(done, 4.5, fill);
}

/// A status badge: a dot and a word. It reports; it does not act, so it is not clickable.
pub(super) fn status_badge(
    ui: &mut egui::Ui,
    label: &str,
    tint: Tint,
    filled: bool,
) -> egui::Response {
    let response = button_raw(ui, label, tint, Lead::Dot { filled }, false, CONTROL);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, label));
    response
}

/// A secondary button: outlined, for actions that are not the main one.
pub(super) fn tool_button(
    ui: &mut egui::Ui,
    p: &Palette,
    label: &str,
    enabled: bool,
) -> egui::Response {
    let tint = if enabled {
        p.secondary_tint()
    } else {
        p.disabled(p.secondary_tint())
    };
    button(ui, label, tint, Lead::None, enabled, CONTROL)
}

/// The primary button of a row (Send): filled when it can act, quiet when it cannot.
#[allow(dead_code)]
pub(super) fn primary_button(
    ui: &mut egui::Ui,
    p: &Palette,
    label: &str,
    enabled: bool,
) -> egui::Response {
    let tint = if enabled {
        p.primary_tint()
    } else {
        p.disabled(p.secondary_tint())
    };
    let spec = ButtonSpec {
        min_width: 76.0,
        ..CONTROL
    };
    button(ui, label, tint, Lead::None, enabled, spec)
}

/// A disclosure button: a chevron and a label that opens a pane below. `active` marks a
/// pane that holds something while closed; `warning` marks unsaved or unapplied content.
pub(super) fn disclosure(
    ui: &mut egui::Ui,
    p: &Palette,
    label: &str,
    open: bool,
    active: bool,
    warning: bool,
) -> egui::Response {
    let tint = if warning {
        p.warning_tint()
    } else if open || active {
        p.accent_tint()
    } else {
        p.ghost_tint()
    };
    button(ui, label, tint, Lead::Chevron { open }, true, CONTROL)
}

/// A checkbox chip for an option: a control-sized chip whose box is ticked when on.
pub(super) fn option_chip(
    ui: &mut egui::Ui,
    p: &Palette,
    on: &mut bool,
    label: &str,
    enabled: bool,
    warning: bool,
) -> egui::Response {
    const BOX: f32 = 14.0;
    let font = FontId::proportional(LABEL);
    let tint = match (*on, warning) {
        (true, true) => p.warning_tint(),
        (true, false) => p.accent_tint(),
        (false, _) => Tint {
            text: p.text,
            ..p.off_tint()
        },
    };
    let tint = if enabled { tint } else { p.disabled(tint) };
    let text_width = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), tint.text)
        .size()
        .x;
    let width = CONTROL.pad * 2.0 + BOX + GAP + text_width;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(width, CONTROL_HEIGHT), sense);
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let tint = if response.hovered() && enabled {
            tint.pressed(0.1)
        } else {
            tint
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            CornerRadius::same(CONTROL_RADIUS),
            tint.fill,
            Stroke::new(1.0, tint.stroke),
            StrokeKind::Inside,
        );
        let box_rect = egui::Rect::from_center_size(
            Pos2::new(rect.left() + CONTROL.pad + BOX / 2.0, rect.center().y),
            Vec2::splat(BOX),
        );
        if *on {
            painter.rect_filled(box_rect, CornerRadius::same(4), tint.text);
            let c = box_rect.center();
            painter.add(egui::Shape::line(
                vec![
                    c + Vec2::new(-3.6, 0.2),
                    c + Vec2::new(-1.2, 2.8),
                    c + Vec2::new(3.8, -2.8),
                ],
                Stroke::new(1.8, tint.fill),
            ));
        } else {
            painter.rect_stroke(
                box_rect,
                CornerRadius::same(4),
                Stroke::new(1.5, mix(tint.text, tint.fill, 0.35)),
                StrokeKind::Inside,
            );
        }
        painter.text(
            Pos2::new(box_rect.right() + GAP, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            font,
            tint.text,
        );
    }
    let state = *on;
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, state, label));
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

/// An on/off switch: a pill with a knob, filled with the brand colour when on.
pub(super) fn switch(ui: &mut egui::Ui, p: &Palette, on: &mut bool, label: &str) -> egui::Response {
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(40.0, 22.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(response.id, *on);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(11), mix(p.border, p.primary, t));
    let x = egui::lerp((rect.left() + 11.0)..=(rect.right() - 11.0), t);
    painter.circle_filled(
        Pos2::new(x, rect.center().y),
        8.0,
        mix(p.muted, p.on_primary, t),
    );
    let state = *on;
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, state, label));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Mutually exclusive choices (text size, theme) in a right-to-left row; true when changed.
pub(super) fn choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    p: &Palette,
    value: &mut T,
    options: &[(T, &str)],
) -> bool {
    let mut changed = false;
    // The row runs right to left: add the last option first so they read left to right.
    for &(option, label) in options.iter().rev() {
        let tint = if *value == option {
            p.accent_tint()
        } else {
            Tint {
                text: p.text,
                ..p.off_tint()
            }
        };
        if button(ui, label, tint, Lead::None, true, CONTROL).clicked() && *value != option {
            *value = option;
            changed = true;
        }
    }
    changed
}

/// A slider whose rail shows on a card and fills with the brand colour up to the handle.
pub(super) fn slider(ui: &mut egui::Ui, p: &Palette, slider: egui::Slider<'_>) -> egui::Response {
    ui.scope(|ui| {
        let visuals = ui.visuals_mut();
        visuals.widgets.inactive.bg_fill = p.border;
        visuals.slider_trailing_fill = true;
        visuals.selection.bg_fill = p.primary;
        ui.add(slider)
    })
    .inner
}

/// Text boxes and dropdowns added inside take the shape of the kit's buttons: the same
/// height, the same round ends, the same fill and outline, the same label font. Put only
/// those controls inside, so nothing else changes size.
pub(super) fn fields<R>(ui: &mut egui::Ui, p: &Palette, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.scope(|ui| {
        let style = ui.style_mut();
        style.spacing.interact_size.y = CONTROL_HEIGHT;
        style.spacing.button_padding = Vec2::new(CONTROL.pad, 4.0);
        style
            .text_styles
            .insert(egui::TextStyle::Button, crate::fonts::semibold(LABEL));
        let visuals = &mut style.visuals;
        visuals.extreme_bg_color = p.surface;
        for widget in [
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
            &mut visuals.widgets.open,
        ] {
            widget.corner_radius = CornerRadius::same(CONTROL_RADIUS);
            widget.bg_fill = p.surface;
            widget.weak_bg_fill = p.surface;
            widget.bg_stroke = Stroke::new(1.0, p.border);
            widget.fg_stroke = Stroke::new(1.0, p.text);
            widget.expansion = 0.0;
        }
        let lit = Stroke::new(1.0, mix(p.border, p.accent, 0.5));
        visuals.widgets.hovered.bg_stroke = lit;
        visuals.widgets.open.bg_stroke = lit;
        add(ui)
    })
    .inner
}

/// A one-line text box in the shape of the kit's buttons, `width` points wide.
pub(super) fn text_field(
    ui: &mut egui::Ui,
    p: &Palette,
    width: f32,
    edit: TextEdit<'_>,
) -> egui::Response {
    let pad = CONTROL.pad;
    fields(ui, p, |ui| {
        ui.add(
            edit.margin(Margin::symmetric(pad as i8, 0))
                .desired_width((width - 2.0 * pad).max(0.0))
                .min_size(Vec2::new(width, CONTROL_HEIGHT)),
        )
    })
}

/// A text link that opens in the browser.
pub(super) fn link(ui: &mut egui::Ui, p: &Palette, label: &str, url: &str) {
    let response = ui
        .add(
            egui::Label::new(RichText::new(label).size(LABEL).color(p.accent).underline())
                .sense(Sense::click()),
        )
        .on_hover_text(url)
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked() {
        let _ = auth::open_browser_url(url);
    }
}

/// An amber note for something the user should know or fix.
pub(super) fn notice(ui: &mut egui::Ui, p: &Palette, text: &str) {
    Frame::new()
        .fill(p.warn_bg)
        .stroke(Stroke::new(1.0, mix(p.warn_bg, p.amber, 0.55)))
        .corner_radius(CornerRadius::same(CONTROL_RADIUS))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(RichText::new(text).size(CAPTION).color(p.amber)).wrap());
        });
}
