//! SikaDive "Candy blocks" (design option B): the expanded bar as a small app. A dark rail
//! of colour tiles lists the sections — Ask, Activity, Settings, Account and Help — and the
//! chosen section fills the right. Ask is three things: what to do, Connect, and the box to
//! type in; everything else about a session lives in Settings › Advanced.
use super::*;

/// Width of the left rail, in UI points.
// The sizes below are the canvas mock-up's pixels divided by 1.3, the default UI scale.
const RAIL_WIDTH: f32 = 64.0;
/// Gap between the rail and the section, in UI points.
const RAIL_GAP: f32 = 12.0;
/// One rail entry: a colour tile; the section's name is its tooltip.
const NAV_TILE: Vec2 = Vec2::new(44.0, 44.0);
const NAV_ROW_HEIGHT: f32 = 52.0;
/// The two window buttons at the foot of the rail (shrink, close).
const RAIL_FOOT: f32 = 76.0;
/// Corner of the big tiles (rail, hero, session, suggestions).
const TILE_RADIUS: u8 = 22;
/// Gap between tiles.
const TILE_GAP: f32 = 11.0;
/// Width of the dark session tile (usage and Connect) beside the hero.
const SESSION_TILE_WIDTH: f32 = 238.0;
/// Height of the hero and session tiles, without their inner margin.
const HERO_HEIGHT: f32 = 156.0;
const TILE_MARGIN: i8 = 18;
/// Connect and the microphone, side by side at the foot of the session tile.
const SESSION_ROW: f32 = 42.0;
/// Height of the bar that holds the question box, the option chips and Send.
const COMPOSER_HEIGHT: f32 = 48.0;
/// Width of the three-dot capsule the composer's switches fold into.
const OPTIONS_DOTS: f32 = 30.0;
/// Seconds the switches stay open after the pointer has left them.
const OPTIONS_GRACE: f64 = 0.35;
/// A chip of the composer bar.
const BAR_CHIP: ButtonSpec = ButtonSpec {
    font: 12.5,
    height: 34.0,
    min_width: 0.0,
    pad: 12.0,
    radius: 17,
};
/// The full-width Connect / Stop / Sign in button of the session tile.
const SESSION_BUTTON: ButtonSpec = ButtonSpec {
    font: 15.0,
    height: SESSION_ROW,
    min_width: SESSION_TILE_WIDTH - 2.0 * TILE_MARGIN as f32 - SESSION_ROW - 8.0,
    pad: 14.0,
    radius: 16,
};
/// Height of the conversation (or the suggestion tiles) before it stretches, or gives way,
/// to end level with the window.
const CONVERSATION_MIN_HEIGHT: f32 = 204.0;
/// The conversation is never squeezed below this.
const CONVERSATION_FLOOR: f32 = 96.0;
/// The least height a section keeps under its heading, however much is above it.
const SECTION_MIN_ROOM: f32 = 120.0;
/// The most the stretching part of Ask or Activity gives up before the section scrolls.
const SECTION_MAX_SHRINK: f32 = 160.0;
/// Questions offered while the conversation is empty; a click puts one in the prompt.
const SUGGESTIONS: [&str; 3] = [
    "What am I looking at?",
    "Explain this error",
    "Show me where to click",
];

pub const SIKASIO_URL: &str = "https://sikasio.com";
pub const GUIDE_URL: &str = "https://github.com/AhmedSayedSk/sikadive/blob/main/docs/USAGE.md";
pub const ISSUES_URL: &str = "https://github.com/AhmedSayedSk/sikadive/issues";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavSection {
    #[default]
    Ask,
    Activity,
    Settings,
    Account,
    Help,
}

impl NavSection {
    pub const ALL: [Self; 5] = [
        Self::Ask,
        Self::Activity,
        Self::Settings,
        Self::Account,
        Self::Help,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Ask => "Ask",
            Self::Activity => "Activity",
            Self::Settings => "Settings",
            Self::Account => "Account",
            Self::Help => "Help",
        }
    }

    fn hint(self) -> &'static str {
        match self {
            Self::Ask => "Ask about your screen and see the conversation",
            Self::Activity => "Everything that happened in this session",
            Self::Settings => "How SikaDive looks, listens and draws",
            Self::Account => "Your ChatGPT sign-in and saved accounts",
            Self::Help => "Shortcuts, privacy and where to get help",
        }
    }

    /// A section named in `SIKADIVE_BAR_SECTION` (ask, activity, settings, account, help).
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|section| section.label().eq_ignore_ascii_case(name.trim()))
    }

    /// The colour of this section's tile in the rail.
    fn color(self) -> Color32 {
        match self {
            Self::Ask => candy::CORAL,
            Self::Activity => candy::MINT,
            Self::Settings => candy::BLUE,
            Self::Account => candy::VIOLET,
            Self::Help => candy::YELLOW,
        }
    }

    /// The section that shows a pane opened from elsewhere (a badge, the planner, a shortcut).
    /// Session instructions and the planner are advanced: they open under Settings.
    pub fn for_pane(pane: BarPane, tab: SettingsTab) -> Self {
        match pane {
            BarPane::Context | BarPane::Planner => Self::Settings,
            BarPane::Log => Self::Activity,
            BarPane::Settings if tab == SettingsTab::Account => Self::Account,
            BarPane::Settings => Self::Settings,
        }
    }
}

/// Internet use of the current or last session, from the byte counters of the WebRTC
/// helper (video, audio and the data channel together). Nothing is counted — because
/// nothing is sent — while no session is running.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NetworkUsage {
    pub sent: u64,
    pub received: u64,
    /// Bits per second over the last report interval.
    pub up_bps: f64,
    pub down_bps: f64,
    pub live: bool,
    last: Option<Instant>,
}

impl NetworkUsage {
    /// A new session starts counting from zero.
    pub fn start(&mut self) {
        *self = Self {
            live: true,
            ..Self::default()
        };
    }

    /// Take the helper's running totals and work out the current speed.
    pub fn record(&mut self, sent: u64, received: u64, now: Instant) {
        if let Some(last) = self.last {
            let seconds = now.saturating_duration_since(last).as_secs_f64();
            if seconds > 0.0 {
                self.up_bps = sent.saturating_sub(self.sent) as f64 * 8.0 / seconds;
                self.down_bps = received.saturating_sub(self.received) as f64 * 8.0 / seconds;
            }
        }
        self.sent = sent;
        self.received = received;
        self.live = true;
        self.last = Some(now);
    }

    /// The session ended: keep its totals, drop the speed.
    pub fn stop(&mut self) {
        self.live = false;
        self.up_bps = 0.0;
        self.down_bps = 0.0;
        self.last = None;
    }

    pub fn total(&self) -> u64 {
        self.sent + self.received
    }
}

/// "0 KB", "512 KB", "12.4 MB", "1.20 GB".
pub fn format_bytes(bytes: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    let value = bytes as f64;
    if value < MB {
        format!("{:.0} KB", value / 1024.0)
    } else if value < MB * 1024.0 {
        format!("{:.1} MB", value / MB)
    } else {
        format!("{:.2} GB", value / (MB * 1024.0))
    }
}

/// "64 kbps", "1.1 Mbps".
pub fn format_rate(bits_per_second: f64) -> String {
    if bits_per_second < 1_000_000.0 {
        format!("{:.0} kbps", bits_per_second / 1000.0)
    } else {
        format!("{:.1} Mbps", bits_per_second / 1_000_000.0)
    }
}

/// Most earlier turns handed to a new connection, and the most characters kept of each.
const RECAP_TURNS: usize = 8;
const RECAP_TURN_CHARS: usize = 320;

impl BarState {
    /// The session notes for a new connection, followed by a recap of the conversation so
    /// far. Every connection starts with an empty memory on the service's side; without the
    /// recap, reconnecting (after Stop, a dropped link or the service's idle timeout) makes
    /// the model ask what you were talking about. Spoken questions are not transcribed
    /// locally, so the recap holds typed questions and the answers. "Clear log" empties it.
    pub(super) fn context_with_recap(
        &self,
        notes: Option<String>,
        skip_newest_question: bool,
    ) -> Option<String> {
        let mut turns = conversation_turns(&self.logs);
        // The question being sent with this connection is not history yet.
        if skip_newest_question && turns.last().is_some_and(|(mine, _)| *mine) {
            turns.pop();
        }
        if turns.is_empty() {
            return notes;
        }
        let start = turns.len().saturating_sub(RECAP_TURNS);
        let mut recap = String::from(
            "Earlier in this conversation, before this connection (oldest first). \
             It is background for follow-up questions: do not repeat or redo it.",
        );
        for (mine, text) in &turns[start..] {
            let text: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
            let short: String = text.chars().take(RECAP_TURN_CHARS).collect();
            recap.push_str(if *mine {
                "\nThe user typed: "
            } else {
                "\nYou answered: "
            });
            recap.push_str(&short);
        }
        Some(match notes {
            Some(notes) => format!("{notes}\n\n{recap}"),
            None => recap,
        })
    }

    /// Show a section and keep the matching pane open for code that reads `pane`.
    pub(super) fn show_section(&mut self, section: NavSection) {
        self.nav = section;
        self.pane = match section {
            NavSection::Ask => None,
            NavSection::Activity => Some(BarPane::Log),
            NavSection::Settings => {
                if self.settings.tab == SettingsTab::Account {
                    self.settings.tab = SettingsTab::General;
                }
                // Session instructions or the planner stay open under Advanced.
                self.pane
                    .filter(|pane| matches!(pane, BarPane::Context | BarPane::Planner))
                    .or(Some(BarPane::Settings))
            }
            NavSection::Account => {
                self.settings.tab = SettingsTab::Account;
                Some(BarPane::Settings)
            }
            NavSection::Help => None,
        };
    }
}

/// The rail and the session tile are dark in both themes.
fn rail_fill(p: &Palette) -> Color32 {
    if p.dark { p.input } else { candy::INK }
}

/// One solid colour tile with ink content: the hero and the suggestions.
fn tile_frame(fill: Color32) -> Frame {
    Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(TILE_RADIUS))
        .inner_margin(Margin::same(TILE_MARGIN))
}

/// Small line icons drawn as shapes, so they never depend on an emoji font being installed.
fn paint_nav_icon(painter: &egui::Painter, section: NavSection, c: Pos2, color: Color32) {
    let stroke = Stroke::new(1.9, color);
    match section {
        NavSection::Ask => {
            // Speech bubble with a tail at the bottom left.
            let body = egui::Rect::from_center_size(c - Vec2::new(0.0, 1.5), Vec2::new(15.0, 11.0));
            painter.rect_stroke(body, CornerRadius::same(4), stroke, StrokeKind::Middle);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(body.left() + 3.0, body.bottom() - 0.5),
                    Pos2::new(body.left() + 7.0, body.bottom() - 0.5),
                    Pos2::new(body.left() + 2.5, body.bottom() + 4.0),
                ],
                color,
                Stroke::NONE,
            ));
        }
        NavSection::Activity => {
            // A list: a dot and a line per row.
            for dy in [-5.0, 0.0, 5.0] {
                painter.circle_filled(c + Vec2::new(-6.0, dy), 1.3, color);
                painter.line_segment([c + Vec2::new(-3.0, dy), c + Vec2::new(7.0, dy)], stroke);
            }
        }
        NavSection::Settings => {
            // Gear: a ring and eight teeth.
            painter.circle_stroke(c, 4.2, stroke);
            for i in 0..8 {
                let dir = Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
                painter.line_segment([c + dir * 5.4, c + dir * 7.6], Stroke::new(2.2, color));
            }
        }
        NavSection::Account => {
            // Head and shoulders.
            painter.circle_stroke(c - Vec2::new(0.0, 3.5), 3.4, stroke);
            let shoulders: Vec<Pos2> = (0..=12)
                .map(|i| {
                    let t = std::f32::consts::PI * (i as f32 / 12.0);
                    c + Vec2::new(-6.5 * t.cos(), 7.5 - 4.5 * t.sin())
                })
                .collect();
            painter.add(egui::Shape::line(shoulders, stroke));
        }
        NavSection::Help => {
            painter.circle_stroke(c, 7.2, stroke);
            painter.text(
                c + Vec2::new(0.0, 0.5),
                egui::Align2::CENTER_CENTER,
                "?",
                FontId::proportional(11.0),
                color,
            );
        }
    }
}

/// The icon of a suggestion tile: a magnifier, a warning triangle, a pointer.
fn paint_suggestion_icon(painter: &egui::Painter, index: usize, c: Pos2, color: Color32) {
    let stroke = Stroke::new(2.2, color);
    match index {
        0 => {
            painter.circle_stroke(c - Vec2::splat(2.0), 6.5, stroke);
            painter.line_segment([c + Vec2::splat(3.0), c + Vec2::splat(9.0)], stroke);
        }
        1 => {
            let points = vec![
                c + Vec2::new(0.0, -9.0),
                c + Vec2::new(10.0, 8.0),
                c + Vec2::new(-10.0, 8.0),
            ];
            painter.add(egui::Shape::closed_line(points, stroke));
            painter.line_segment([c + Vec2::new(0.0, -3.0), c + Vec2::new(0.0, 2.0)], stroke);
            painter.circle_filled(c + Vec2::new(0.0, 5.2), 1.3, color);
        }
        _ => {
            let points = vec![
                c + Vec2::new(-7.0, -9.0),
                c + Vec2::new(9.0, -1.0),
                c + Vec2::new(1.5, 1.5),
                c + Vec2::new(-1.0, 9.0),
            ];
            painter.add(egui::Shape::closed_line(points, stroke));
        }
    }
}

/// One row of the rail: icon, label and an optional count or dot on the right.
fn nav_item(
    ui: &mut egui::Ui,
    p: &Palette,
    section: NavSection,
    selected: bool,
    badge: Option<(String, Color32)>,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(RAIL_WIDTH, NAV_ROW_HEIGHT), Sense::click());
    let tile = egui::Rect::from_center_size(
        Pos2::new(rect.center().x, rect.top() + NAV_TILE.y / 2.0),
        NAV_TILE,
    );
    // The chosen section is a full colour tile; the others show their colour in the icon.
    let color = section.color();
    let raised = mix(rail_fill(p), candy::CREAM, 0.1);
    let (fill, icon) = if selected {
        (color, candy::INK)
    } else if response.hovered() {
        (mix(raised, color, 0.18), color)
    } else {
        (raised, color)
    };
    let painter = ui.painter();
    painter.rect_filled(tile, CornerRadius::same(16), fill);
    paint_nav_icon(painter, section, tile.center(), icon);
    if let Some((text, color)) = badge {
        let at = Pos2::new(tile.right() - 3.0, tile.top() + 3.0);
        if text.is_empty() {
            painter.circle_filled(at, 5.0, color);
            painter.circle_stroke(at, 5.0, Stroke::new(2.0, rail_fill(p)));
        } else {
            let galley = painter.layout_no_wrap(text, FontId::proportional(10.0), candy::INK);
            let pill = egui::Rect::from_center_size(
                at - Vec2::new(galley.size().x / 2.0 - 2.0, 0.0),
                Vec2::new(galley.size().x + 8.0, 14.0),
            );
            painter.rect_filled(pill, CornerRadius::same(7), candy::CREAM);
            painter.galley(pill.center() - galley.size() / 2.0, galley, candy::INK);
        }
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Tab, true, selected, section.label())
    });
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

impl BarApp {
    pub(super) fn expanded_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, now: Instant) {
        let p = self.palette;
        // One height for every section: the window's, without its margins.
        let height = self.full_window_height(ctx) - 2.0 * f32::from(EXPANDED_MARGIN);
        self.section_height = height;
        // Reserve the rail background now and size it once both columns are laid out.
        let rail_bg = ui.painter().add(egui::Shape::Noop);
        let row = ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = RAIL_GAP;
            let rail = ui.vertical(|ui| {
                ui.set_width(RAIL_WIDTH);
                self.rail_ui(ui, ctx);
            });
            let section = ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = Vec2::new(kit::GAP, TILE_GAP);
                let top = ui.cursor().top();
                // Ask opens with its hero tile, which carries the title and the controls.
                if self.state.nav == NavSection::Ask {
                    self.ask_hero_ui(ui);
                } else {
                    self.section_header_ui(ui, ctx);
                }
                // Whatever needs an answer shows in every section, not only in Ask.
                if self.state.pending_confirm.is_some() {
                    self.confirm_banner_ui(ui);
                }
                if self.state.sign_in.is_visible() {
                    self.sign_in_panel_ui(ui, ctx, now);
                }
                // What is left under the heading belongs to the section. A section longer than
                // that scrolls inside it; the window keeps its size.
                let room = (height - (ui.cursor().top() - top)).max(SECTION_MIN_ROOM);
                let body = ScrollArea::vertical()
                    .id_salt(("section", self.state.nav.label()))
                    .max_height(room)
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.state.nav {
                        NavSection::Ask => self.ask_section_ui(ui, ctx, now),
                        NavSection::Activity => self.log_drawer_ui(ui, ctx, now),
                        NavSection::Settings => self.settings_section_ui(ui, ctx, now),
                        NavSection::Account => self.account_section_ui(ui),
                        NavSection::Help => self.help_section_ui(ui, ctx),
                    });
                (room, body.content_size.y)
            });
            (rail.response.rect, section.inner)
        });
        let (mut rail_rect, (room, natural)) = row.inner;

        // Ask and Activity have a part that stretches: the conversation and the log take the
        // height that is left, or give some up, so the section ends level with the window.
        let fills = matches!(self.state.nav, NavSection::Ask | NavSection::Activity);
        let fill = if fills {
            // A point short of the room, so rounding never calls for a scroll bar.
            (self.section_fill + room - 1.0 - natural).max(-SECTION_MAX_SHRINK)
        } else {
            0.0
        };
        if (fill - self.section_fill).abs() > 0.5 {
            self.section_fill = fill;
            ctx.request_repaint();
        }

        // The rail is one dark rounded block, as tall as the window's content.
        rail_rect.max.y = rail_rect.min.y + height;
        let bg = rail_rect;
        ui.painter().set(
            rail_bg,
            egui::Shape::rect_filled(bg, CornerRadius::same(TILE_RADIUS), rail_fill(&p)),
        );
    }

    /// Switch section from the rail.
    pub(super) fn open_section(&mut self, ctx: &egui::Context, section: NavSection) {
        if self.state.nav == section {
            return;
        }
        self.flush_settings(ctx);
        self.state.show_section(section);
        ctx.request_repaint();
    }

    fn rail_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = self.palette;
        let top = ui.cursor().top();
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add_space(10.0);
        ui.vertical_centered(|ui| {
            ui.add(
                egui::Image::new(&self.mark)
                    .fit_to_exact_size(Vec2::splat(40.0))
                    .corner_radius(CornerRadius::same(13))
                    .alt_text("SikaDive"),
            )
            .on_hover_text("SikaDive — hold and drag an empty part of the window to move it");
        });
        ui.add_space(14.0);
        for section in NavSection::ALL {
            let badge = match section {
                NavSection::Activity if !self.state.logs.is_empty() => {
                    Some((self.state.logs.len().to_string(), p.muted))
                }
                NavSection::Account if self.state.needs_sign_in() => {
                    Some((String::new(), candy::YELLOW))
                }
                _ => None,
            };
            if nav_item(ui, &p, section, self.state.nav == section, badge)
                .on_hover_text(format!("{} — {}", section.label(), section.hint()))
                .clicked()
            {
                self.open_section(ctx, section);
            }
        }

        // Foot of the rail: shrink to the pill, and close. It sits at the window's bottom.
        let used = ui.cursor().top() - top;
        self.rail_foot_height = RAIL_FOOT;
        ui.add_space((self.section_height - used - RAIL_FOOT).max(8.0));
        let ghost = Tint::solid(Color32::TRANSPARENT, candy::CREAM);
        let spec = ButtonSpec {
            font: 20.0,
            height: 34.0,
            min_width: 44.0,
            pad: 6.0,
            radius: 14,
        };
        let hide_on_close =
            self.state.close_behavior(self.tray.is_available()) == CloseBehavior::HideToTray;
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            if button(ui, "", ghost, Lead::Chevron { open: true }, true, spec)
                .on_hover_text("Shrink to the compact bar")
                .clicked()
            {
                self.flush_settings(ctx);
                self.state.expanded = false;
                ctx.request_repaint();
            }
            if button(ui, "×", ghost, Lead::None, true, spec)
                .on_hover_text(if hide_on_close {
                    "Hide to system tray"
                } else {
                    "Close SikaDive"
                })
                .clicked()
            {
                if hide_on_close {
                    self.hide_to_tray(ctx);
                } else {
                    self.quit_app(ctx);
                }
            }
        });
    }

    /// Ask, top row: the hero tile (what to do now, the status and the window controls)
    /// beside the dark session tile (usage and Connect).
    fn ask_hero_ui(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let (title, body) = self.conversation_empty_text();
        let fill = match self.state.connection {
            ConnectionState::Connected => candy::MINT,
            ConnectionState::Connecting | ConnectionState::Demo => candy::BLUE,
            ConnectionState::Disconnected => candy::YELLOW,
        };
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = TILE_GAP;
            let hero_width = ui.available_width() - SESSION_TILE_WIDTH - TILE_GAP;
            tile_frame(fill).show(ui, |ui| {
                // The row above lays things side by side; inside a tile they stack.
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.set_width(hero_width - 2.0 * TILE_MARGIN as f32);
                    ui.set_min_height(HERO_HEIGHT);
                    ui.spacing_mut().item_spacing.y = 6.0;
                    let top = ui.cursor().top();
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let label = match self.state.connection {
                            ConnectionState::Connected => "Live",
                            ConnectionState::Connecting => "Connecting…",
                            ConnectionState::Demo => "Preview",
                            ConnectionState::Disconnected => "Ready",
                        };
                        ui.label(
                            RichText::new("SikaDive")
                                .font(crate::fonts::display(15.0))
                                .color(candy::INK),
                        );
                        // The status: an ink pill with a dot in the tile's own colour.
                        let pill = ButtonSpec {
                            font: 11.5,
                            height: 26.0,
                            min_width: 0.0,
                            pad: 11.0,
                            radius: 13,
                        };
                        let tint = Tint {
                            fill: candy::INK,
                            stroke: candy::INK,
                            text: candy::CREAM,
                        };
                        button_raw(ui, label, tint, Lead::Dot { filled: true }, false, pill)
                            .on_hover_text(format!("{} session", self.mode_badge()));
                    });
                    // The heading and its one line sit at the foot of the tile.
                    let heading = ui.painter().layout(
                        title.to_owned(),
                        crate::fonts::display(33.0),
                        candy::INK,
                        ui.available_width(),
                    );
                    let line = ui.painter().layout(
                        body.to_owned(),
                        FontId::proportional(kit::BODY),
                        candy::INK,
                        ui.available_width(),
                    );
                    let used = ui.cursor().top() - top;
                    let text_height = heading.size().y + 6.0 + line.size().y;
                    ui.add_space((HERO_HEIGHT - used - text_height - 6.0).max(8.0));
                    ui.add(
                        egui::Label::new(
                            RichText::new(title)
                                .font(crate::fonts::display(33.0))
                                .color(candy::INK),
                        )
                        .wrap(),
                    );
                    ui.add(
                        egui::Label::new(RichText::new(body).size(kit::BODY).color(candy::INK))
                            .wrap(),
                    );
                });
            });

            // The session tile is dark in both themes, so it uses the dark palette.
            let dark = Palette::CANDY_DARK;
            let tile = tile_frame(rail_fill(&p)).show(ui, |ui| {
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.set_width(SESSION_TILE_WIDTH - 2.0 * TILE_MARGIN as f32);
                    ui.set_min_height(HERO_HEIGHT);
                    ui.spacing_mut().item_spacing.y = 6.0;
                    let top = ui.cursor().top();
                    self.usage_rows_ui(ui, &dark);
                    // Connect and the microphone sit at the foot of the tile.
                    let used = ui.cursor().top() - top;
                    ui.add_space((HERO_HEIGHT - used - SESSION_ROW - 6.0).max(8.0));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let session =
                            primary_session_button(ui, &dark, &self.state, SESSION_BUTTON);
                        self.on_session_button(&session);
                        // The microphone: a coral tile while it is on.
                        let mut mic_palette = dark;
                        mic_palette.accent_bg = candy::CORAL;
                        mic_palette.accent = candy::INK;
                        let spec = ButtonSpec {
                            font: 17.0,
                            height: SESSION_ROW,
                            min_width: SESSION_ROW,
                            pad: 6.0,
                            radius: 16,
                        };
                        let mic = mic_button(
                            ui,
                            &mic_palette,
                            &self.state,
                            self.mic_smoother.value(),
                            spec,
                        );
                        if mic.clicked()
                            && let Some(action) = self.state.toggle_mic()
                        {
                            self.dispatch(action);
                        }
                    });
                });
            });
            tile.response.on_hover_text(self.usage_hint());
        });
    }

    /// What this account and this session have used: Codex quota and internet data.
    fn usage_rows_ui(&self, ui: &mut egui::Ui, p: &Palette) {
        let p = *p;
        let account = self.state.diagnostics.report.as_ref().map(|r| &r.account);
        let network = self.state.network;
        {
            {
                match account.and_then(|a| a.used_percent) {
                    Some(used) => {
                        let limit = account.and_then(|a| a.limit_reached) == Some(true);
                        let (value, color) = if limit {
                            ("Limit reached".to_owned(), p.red_text)
                        } else if used >= 80 {
                            (format!("{used}%"), p.amber)
                        } else {
                            (format!("{used}%"), p.text)
                        };
                        // Say which period the figure covers: "Codex · 5-hour", "Codex · weekly".
                        let name = |seconds: Option<u64>| match seconds {
                            Some(s) => format!("Codex · {}", crate::protocol::usage_window_name(s)),
                            None => "Codex limit".to_owned(),
                        };
                        let window = account.and_then(|a| a.window_seconds);
                        kit::key_value(ui, &p, &name(window), &value, color);
                        let fill = if limit {
                            p.red
                        } else if used >= 80 {
                            p.amber
                        } else {
                            candy::MINT
                        };
                        kit::meter(ui, &p, used.min(100) as f32 / 100.0, fill);
                        if let Some(long) = account.and_then(|a| a.long_used_percent) {
                            let window = account.and_then(|a| a.long_window_seconds);
                            let color = if long >= 80 { p.amber } else { p.text };
                            kit::key_value(ui, &p, &name(window), &format!("{long}%"), color);
                            let fill = if long >= 80 { p.amber } else { candy::VIOLET };
                            kit::meter(ui, &p, long.min(100) as f32 / 100.0, fill);
                        }
                    }
                    None => kit::key_value(ui, &p, "Codex", "—", p.faint),
                }

                ui.add_space(2.0);
                kit::key_value(ui, &p, "Internet", &format_bytes(network.total()), p.text);
                let note = if network.live {
                    format!("Sending {}", format_rate(network.up_bps))
                } else if network.total() > 0 {
                    "Last session".to_owned()
                } else {
                    "Nothing sent yet".to_owned()
                };
                ui.label(RichText::new(note).size(kit::CAPTION).color(p.faint));
            }
        }
    }

    /// The fine print of the usage rows, shown when the pointer rests on the session tile.
    fn usage_hint(&self) -> String {
        let account = self.state.diagnostics.report.as_ref().map(|r| &r.account);
        let network = self.state.network;
        let plan = account
            .and_then(|a| a.plan_type.as_deref())
            .unwrap_or("ChatGPT");
        // Which period each Codex figure covers and when it starts again, as far as the
        // service says.
        let period = |used: Option<u64>, window: Option<u64>, reset: Option<u64>| {
            let used = used?;
            let mut line = match window {
                Some(s) => format!(
                    "Codex, {} limit: {used}% used",
                    crate::protocol::usage_window_name(s)
                ),
                None => {
                    format!("Codex limit: {used}% used (the service did not say for which period)")
                }
            };
            if let Some(reset) = reset {
                line.push_str(&format!(
                    ", starts again {}",
                    crate::protocol::usage_reset_text(reset)
                ));
            }
            Some(line)
        };
        let codex: Vec<String> = [
            period(
                account.and_then(|a| a.used_percent),
                account.and_then(|a| a.window_seconds),
                account.and_then(|a| a.reset_after_seconds),
            ),
            period(
                account.and_then(|a| a.long_used_percent),
                account.and_then(|a| a.long_window_seconds),
                account.and_then(|a| a.long_reset_after_seconds),
            ),
        ]
        .into_iter()
        .flatten()
        .collect();
        let codex = if codex.is_empty() {
            "Codex: usage not checked yet".to_owned()
        } else {
            codex.join("\n")
        };
        format!(
            "{codex}\nOn your {plan} plan.\n\
             Internet: sent {} · received {}{}\n\
             SikaDive sends nothing until you connect.",
            format_bytes(network.sent),
            format_bytes(network.received),
            if network.live {
                format!(
                    "\nNow: up {} · down {}",
                    format_rate(network.up_bps),
                    format_rate(network.down_bps)
                )
            } else {
                String::new()
            },
        )
    }

    /// Section title with the session controls on the right, and one line of guidance below.
    fn section_header_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = self.palette;
        let (subtitle, subtitle_color) = self.section_subtitle();
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.horizontal(|ui| {
                ui.set_min_height(kit::CONTROL_HEIGHT);
                ui.label(
                    RichText::new(self.state.nav.label())
                        .font(crate::fonts::display(kit::TITLE + 2.0))
                        .color(p.text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    self.header_controls_ui(ui, ctx);
                });
            });
            ui.add(
                egui::Label::new(
                    RichText::new(subtitle)
                        .size(kit::LABEL)
                        .color(subtitle_color),
                )
                .wrap(),
            );
        });
    }

    /// One line under the section title: what to do next in Ask, the save state in Settings.
    fn section_subtitle(&self) -> (&'static str, Color32) {
        let p = &self.palette;
        match self.state.nav {
            NavSection::Ask => match self.state.connection {
                ConnectionState::Connected => (
                    "Live — SikaDive sees what you shared. Ask by voice or text.",
                    p.muted,
                ),
                ConnectionState::Connecting => (
                    "Connecting — choose what to share in your desktop's dialog.",
                    p.muted,
                ),
                ConnectionState::Demo => ("Showing a test drawing on your screen.", p.muted),
                ConnectionState::Disconnected if self.state.needs_sign_in() => {
                    ("Sign in with your ChatGPT account to start.", p.muted)
                }
                ConnectionState::Disconnected => (
                    "Connect, choose a window to share, then ask by voice or text.",
                    p.muted,
                ),
            },
            NavSection::Activity => ("Everything that happened in this session.", p.muted),
            NavSection::Settings => match &self.state.settings.status {
                SaveStatus::Clean => (
                    "Changes save automatically and apply to your next session.",
                    p.muted,
                ),
                SaveStatus::Pending => ("Saving…", p.amber),
                SaveStatus::Saved => ("Saved.", p.accent),
                SaveStatus::Error(_) => {
                    ("Not saved — open Advanced settings to see why.", p.red_text)
                }
            },
            NavSection::Account => (
                "Your ChatGPT sign-in. Sessions use its Codex quota.",
                p.muted,
            ),
            NavSection::Help => (
                "Staying in control, checking your setup and getting help.",
                p.muted,
            ),
        }
    }

    /// Right side of the header, right to left: close, collapse, microphone, the status
    /// badge and the session-instructions badge — all the same height and corner.
    fn header_controls_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = self.palette;
        // Shrink and close are at the foot of the rail; the header keeps the microphone.
        ui.spacing_mut().item_spacing.x = kit::GAP;
        let mic = mic_button(ui, &p, &self.state, self.mic_smoother.value(), kit::ICON);
        if mic.clicked()
            && let Some(action) = self.state.toggle_mic()
        {
            self.dispatch(action);
        }
        let (label, tint, filled) = match self.state.connection {
            ConnectionState::Connected => ("Live", p.ok_tint(), true),
            ConnectionState::Connecting => ("Connecting…", p.warning_tint(), false),
            ConnectionState::Demo => ("Preview", p.accent_tint(), true),
            ConnectionState::Disconnected => ("Ready", p.off_tint(), false),
        };
        kit::status_badge(ui, label, tint, filled)
            .on_hover_text(format!("{} session", self.mode_badge()));
        if self.state.has_session_context() || self.state.session_context_dirty() {
            let (label, tint) = if self.state.session_context_dirty() {
                ("Instructions edited", p.warning_tint())
            } else {
                ("Instructions on", p.accent_tint())
            };
            let badge = button(
                ui,
                label,
                tint,
                Lead::Dot { filled: true },
                true,
                kit::CONTROL,
            )
            .on_hover_text(self.context_badge_tooltip());
            if badge.clicked() {
                self.toggle_pane(ctx, BarPane::Context);
            }
        }
    }

    /// The conversation: chat bubbles, or — while empty — what to do next and questions to try.
    pub(super) fn conversation_ui(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let turns = conversation_turns(&self.state.logs);
        // The conversation takes the height the window has left: more than its usual
        // smallest in the full window, less when a sign-in panel or a notice needs the room.
        let min_height = (CONVERSATION_MIN_HEIGHT + self.section_fill).max(CONVERSATION_FLOOR);
        let bubble_width = (ui.available_width() * 0.78).max(120.0);
        // Nothing said yet: three questions to try, one colour tile each.
        if turns.is_empty() {
            const GAP: f32 = TILE_GAP;
            const COLORS: [Color32; 3] = [candy::CORAL, candy::BLUE, candy::VIOLET];
            let width = ((ui.available_width() - 2.0 * GAP) / 3.0).floor();
            let mut suggestion = None;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                for (index, (text, color)) in SUGGESTIONS.into_iter().zip(COLORS).enumerate() {
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::new(width, min_height), Sense::click());
                    let fill = if response.hovered() {
                        mix(color, candy::INK, 0.08)
                    } else {
                        color
                    };
                    let painter = ui.painter();
                    painter.rect_filled(rect, CornerRadius::same(TILE_RADIUS), fill);
                    let inner = rect.shrink(TILE_MARGIN as f32);
                    paint_suggestion_icon(
                        painter,
                        index,
                        inner.left_top() + Vec2::splat(11.0),
                        candy::INK,
                    );
                    // The question at the foot of the tile, under a small "TRY ASKING".
                    let question = painter.layout(
                        text.to_owned(),
                        crate::fonts::display(17.0),
                        candy::INK,
                        inner.width(),
                    );
                    let question_top = inner.bottom() - question.size().y;
                    painter.galley(Pos2::new(inner.left(), question_top), question, candy::INK);
                    painter.text(
                        Pos2::new(inner.left(), question_top - 3.0),
                        egui::Align2::LEFT_BOTTOM,
                        "T R Y   A S K I N G",
                        crate::fonts::semibold(8.5),
                        candy::INK,
                    );
                    response
                        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
                    if response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text("Put this question in the box below")
                        .clicked()
                    {
                        suggestion = Some(text);
                    }
                }
            });
            if let Some(text) = suggestion {
                self.state.prompt_draft = text.to_owned();
                self.focus_prompt = true;
            }
            return;
        }
        kit::well(ui, &p, min_height, |ui| {
            ScrollArea::vertical()
                .id_salt("sikadive_conversation")
                // Exactly the height it was given, so the section can be fitted to the window.
                .max_height(min_height)
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (mine, text) in &turns {
                        let layout = if *mine {
                            Layout::right_to_left(Align::TOP)
                        } else {
                            Layout::left_to_right(Align::TOP)
                        };
                        ui.with_layout(layout, |ui| {
                            Frame::new()
                                .fill(if *mine { p.warn_bg } else { p.accent_bg })
                                .corner_radius(CornerRadius::same(kit::CARD_RADIUS))
                                .inner_margin(Margin::symmetric(12, 8))
                                .show(ui, |ui| {
                                    ui.set_max_width(bubble_width);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(text.as_str())
                                                .size(kit::BODY)
                                                .color(p.text),
                                        )
                                        .wrap(),
                                    );
                                });
                        });
                        ui.add_space(6.0);
                    }
                });
        });
    }

    fn conversation_empty_text(&self) -> (&'static str, &'static str) {
        match self.state.connection {
            ConnectionState::Connected => (
                "Listening — ask away",
                "Speak or type. The answer is drawn on your screen.",
            ),
            ConnectionState::Connecting => (
                "Connecting…",
                "Choose what to share in the dialog that opened.",
            ),
            ConnectionState::Demo => (
                "Test drawing on your screen",
                "This is what an answer looks like.",
            ),
            ConnectionState::Disconnected if self.state.needs_sign_in() => (
                "Sign in to get started",
                "SikaDive uses your own ChatGPT account.",
            ),
            ConnectionState::Disconnected => (
                "Ask about anything on your screen",
                "Press Connect and choose a window to share. Answers are spoken and drawn right on your screen.",
            ),
        }
    }

    /// The prompt box and Send.
    pub(super) fn composer_ui(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let running = self.state.is_active();
        // One bar, as in the mock-up: the question, the session's switches, and Send.
        let off = if p.dark {
            p.surface
        } else {
            Color32::from_rgb(241, 233, 219)
        };
        let chip = |ui: &mut egui::Ui, label: &str, on: bool, enabled: bool| {
            let mut tint = Tint::solid(if on { candy::MINT } else { off }, p.text);
            if on {
                tint.text = candy::INK;
            }
            if !enabled {
                tint = p.disabled(tint);
            }
            let response = button_raw(ui, label, tint, Lead::None, enabled, BAR_CHIP);
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, on, label)
            });
            response
        };
        Frame::new()
            .fill(p.input)
            .stroke(Stroke::new(1.5, p.text))
            .corner_radius(CornerRadius::same((COMPOSER_HEIGHT / 2.0) as u8))
            .inner_margin(Margin {
                left: 14,
                right: 7,
                top: 7,
                bottom: 7,
            })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_height(COMPOSER_HEIGHT - 14.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let can_send = !self.state.prompt_draft.trim().is_empty();
                    let send_tint = if can_send {
                        p.primary_tint()
                    } else {
                        p.disabled(p.primary_tint())
                    };
                    let send_spec = ButtonSpec {
                        font: 13.5,
                        pad: 17.0,
                        ..BAR_CHIP
                    };
                    let send = button(ui, "Send", send_tint, Lead::None, can_send, send_spec);

                    // The switches fold into three dots beside Send and open while the pointer
                    // is over them: the question has the bar to itself the rest of the time.
                    // The same switches are always in Settings › Advanced.
                    let options = ui.scope_id().with("composer-options");
                    let (full, last, inside) = ui.ctx().data(|data| {
                        (
                            data.get_temp::<f32>(options.with("width")).unwrap_or(360.0),
                            data.get_temp::<egui::Rect>(options.with("rect")),
                            data.get_temp::<f64>(options.with("inside")),
                        )
                    });
                    let now = ui.input(|input| input.time);
                    let hovered = last.is_some_and(|rect| ui.rect_contains_pointer(rect.expand(3.0)));
                    // A short grace after the pointer leaves, so a slip does not fold them.
                    let open = hovered || inside.is_some_and(|at| now - at < OPTIONS_GRACE);
                    if hovered {
                        ui.ctx()
                            .data_mut(|data| data.insert_temp(options.with("inside"), now));
                    } else if open {
                        ui.ctx().request_repaint_after(Duration::from_millis(80));
                    }
                    let shown = ui.ctx().animate_bool_with_time_and_easing(
                        options,
                        open,
                        0.22,
                        egui::emath::easing::cubic_out,
                    );
                    let width = OPTIONS_DOTS + (full - OPTIONS_DOTS).max(0.0) * shown;
                    let (strip, dots) = ui.allocate_exact_size(
                        egui::vec2(width, BAR_CHIP.height),
                        egui::Sense::hover(),
                    );
                    dots.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, true, "Session options")
                    });
                    ui.ctx()
                        .data_mut(|data| data.insert_temp(options.with("rect"), strip));
                    if shown < 1.0 {
                        let fade = 1.0 - shown;
                        let capsule = egui::Rect::from_min_max(
                            egui::pos2(strip.right() - OPTIONS_DOTS, strip.top()),
                            strip.max,
                        );
                        let painter = ui.painter();
                        painter.rect_filled(
                            capsule,
                            CornerRadius::same(BAR_CHIP.radius),
                            off.gamma_multiply(fade),
                        );
                        for step in [-1.0, 0.0, 1.0] {
                            painter.circle_filled(
                                capsule.center() + egui::vec2(0.0, step * 6.0),
                                1.9,
                                p.text.gamma_multiply(fade),
                            );
                        }
                    }
                    if shown > 0.0 {
                        // The chips keep their place against Send; the strip uncovers them.
                        let place = egui::Rect::from_min_max(
                            egui::pos2(strip.right() - full, strip.top()),
                            strip.max,
                        );
                        let mut chips = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(place)
                                .layout(Layout::right_to_left(Align::Center)),
                        );
                        chips.set_clip_rect(strip.intersect(ui.clip_rect()));
                        chips.multiply_opacity(shown);
                        chips.spacing_mut().item_spacing.x = 6.0;
                        let ui = &mut chips;

                    if chip(ui, "Clear drawings", false, true)
                        .on_hover_text("Erase everything SikaDive has drawn on your screen")
                        .clicked()
                    {
                        self.dispatch(BarAction::ClearOverlay);
                    }
                    if let Some(visible) = self.state.live_overlay {
                        let (tint, hint) = if visible {
                            (p.off_tint(), "Hide the drawings without erasing them")
                        } else {
                            (p.warning_tint(), "Show the hidden drawings")
                        };
                        let eye = button(ui, "", tint, Lead::Eye { visible }, true, BAR_CHIP)
                            .on_hover_text(hint);
                        if eye.clicked()
                            && let Some(action) = self.state.toggle_overlay_visibility()
                        {
                            self.dispatch(action);
                        }
                    }

                    let warming_up = self.state.wake_word && !self.state.wake_ready;
                    let wake_label = if warming_up { "Wake word…" } else { "Wake word" };
                    if chip(ui, wake_label, self.state.wake_word, true)
                        .on_hover_text("Listen on this computer for your wake phrase to start and stop. Change the phrases in Settings.")
                        .clicked()
                    {
                        let action = self.state.toggle_wake_word(!self.state.wake_word);
                        self.dispatch(action);
                    }

                    let mut prefs_changed = false;
                    if system_audio_supported(self.state.base_opts.mode) {
                        let can_change = !running && self.state.base_opts.audio_input.is_none();
                        if chip(ui, "Share audio", self.state.system_audio, can_change)
                            .on_hover_text("Also share what your computer plays — including calls and notifications — from the next Connect.")
                            .clicked()
                        {
                            self.state.system_audio = !self.state.system_audio;
                            prefs_changed = true;
                        }
                    }
                    let overlay_supported = self.state.base_opts.mode != Mode::Android;
                    if chip(
                        ui,
                        "Draw on screen",
                        self.state.overlay,
                        !running && overlay_supported,
                    )
                    .on_hover_text(
                        "Draw answers over your apps. You can click straight through the drawings.",
                    )
                    .clicked()
                    {
                        self.state.overlay = !self.state.overlay;
                        prefs_changed = true;
                    }
                    if prefs_changed {
                        self.dispatch(BarAction::UpdatePrefs {
                            system_audio: self.state.system_audio,
                            overlay: self.state.overlay,
                            hyprland_bindings: self.state.hyprland_bindings,
                            monitors: self.state.monitors.clone(),
                        });
                    }
                        let needed = ui.min_rect().width();
                        ui.ctx()
                            .data_mut(|data| data.insert_temp(options.with("width"), needed));
                    }

                    // The question box has no frame of its own: the bar is its frame.
                    ui.scope(|ui| {
                        let visuals = ui.visuals_mut();
                        visuals.extreme_bg_color = p.input;
                        visuals.selection.stroke = Stroke::NONE;
                        for widget in [
                            &mut visuals.widgets.inactive,
                            &mut visuals.widgets.hovered,
                            &mut visuals.widgets.active,
                        ] {
                            widget.bg_stroke = Stroke::NONE;
                        }
                        self.prompt_field(ui, "Type a question…", send.clicked());
                    });
                });
            });
    }

    /// What the next session shares and does, as checkbox chips, with the drawing tools on
    /// the right. Wraps to a second line when it runs out of room.
    pub(super) fn session_options_ui(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let session_running = self.state.is_active();
        let wake_cfg = self.state.base_opts.wake_config();
        let wake_hint = format!(
            "Listen on this computer for “{}” to start and “{}” to stop. Change the phrases in Settings.",
            wake_cfg.primary_start_phrase(),
            wake_cfg.primary_stop_phrase()
        );
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(kit::GAP);
            let mut prefs_changed = false;

            let overlay_supported = self.state.base_opts.mode != Mode::Android;
            let actions = self.state.base_opts.has_local_actions() && self.state.overlay;
            prefs_changed |= kit::option_chip(
                ui,
                &p,
                &mut self.state.overlay,
                if actions {
                    "Draw on screen + @ff"
                } else {
                    "Draw on screen"
                },
                !session_running && overlay_supported,
                false,
            )
            .on_hover_text(if actions {
                "Draw answers over your apps (click-through) and allow your @ff actions"
            } else {
                "Draw answers over your apps. You can click straight through the drawings."
            })
            .clicked();

            if system_audio_supported(self.state.base_opts.mode) {
                let can_change = !session_running && self.state.base_opts.audio_input.is_none();
                prefs_changed |= kit::option_chip(
                    ui,
                    &p,
                    &mut self.state.system_audio,
                    "Share audio",
                    can_change,
                    false,
                )
                .on_hover_text("Also share what your computer plays — including calls and notifications — from the next Connect.")
                .clicked();
            }

            let mut wake_selected = self.state.wake_word;
            let warming_up = self.state.wake_word && !self.state.wake_ready;
            if kit::option_chip(ui, &p, &mut wake_selected, "Wake word", true, warming_up)
                .on_hover_text(&wake_hint)
                .clicked()
            {
                let action = self.state.toggle_wake_word(wake_selected);
                self.dispatch(action);
            }

            if self.state.base_opts.mode == Mode::Linux
                && self.state.compositor == Compositor::Hyprland
            {
                prefs_changed |= kit::option_chip(
                    ui,
                    &p,
                    &mut self.state.hyprland_bindings,
                    "Shortcuts",
                    !session_running,
                    false,
                )
                .on_hover_text("Tell SikaDive about your described Hyprland Super shortcuts (from the next Connect)")
                .clicked();
            }
            if self.state.base_opts.mode == Mode::Windows {
                let label = self.state.windows_monitor_chip_label();
                let hint = self.state.windows_monitor_hint();
                let tint = if self.state.monitors.is_primary_or_focused() {
                    p.off_tint()
                } else {
                    p.accent_tint()
                };
                if button(ui, &label, tint, Lead::None, !session_running, kit::CONTROL)
                    .on_hover_text(hint)
                    .clicked()
                {
                    let action = self.state.cycle_windows_monitor();
                    self.dispatch(action);
                }
            }
            if prefs_changed {
                self.dispatch(BarAction::UpdatePrefs {
                    system_audio: self.state.system_audio,
                    overlay: self.state.overlay,
                    hyprland_bindings: self.state.hyprland_bindings,
                    monitors: self.state.monitors.clone(),
                });
            }

        });
    }

    /// GNOME draws the overlay through a Shell extension; the last check found it inactive.
    pub(super) fn overlay_extension_missing(&self) -> bool {
        self.state
            .diagnostics
            .report
            .as_ref()
            .and_then(|report| report.check("System & Display", "gnome-overlay-ext"))
            .is_some_and(|check| !matches!(check.severity, ProbeSeverity::Ok))
    }

    /// Settings › Advanced, first block: everything about a session that a new user does
    /// not need on the Ask page — what it shares, its instructions and the planner.
    pub(super) fn session_advanced_ui(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        now: Instant,
    ) {
        let p = self.palette;
        kit::group_label(ui, &p, "This session");
        kit::card(ui, &p, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.label(
                RichText::new("What the next session shares and does.")
                    .size(kit::CAPTION)
                    .color(p.muted),
            );
            #[cfg(target_os = "linux")]
            if self.state.compositor == Compositor::X11 {
                self.display_row(ui);
            }
            self.session_options_ui(ui);
            if self.state.pane != Some(BarPane::Planner) {
                self.planner_controls(ui);
            }
            self.session_panes_row_ui(ui, ctx);
        });
        match self.state.pane {
            Some(BarPane::Context) => self.context_ui(ui, ctx),
            Some(BarPane::Planner) => self.planner_pane_ui(ui, ctx, now),
            Some(BarPane::Log | BarPane::Settings) | None => {}
        }
    }

    /// The two panes that open under "This session": instructions and the planner.
    fn session_panes_row_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = self.palette;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = kit::GAP;
            let has_instructions = self.state.has_session_context();
            let edited = self.state.session_context_dirty();
            if kit::disclosure(
                ui,
                &p,
                "Instructions",
                self.state.pane == Some(BarPane::Context),
                has_instructions,
                edited,
            )
            .on_hover_text(
                "Notes and rules for this session only, like “ask before closing windows”",
            )
            .clicked()
            {
                self.toggle_pane(ctx, BarPane::Context);
            }

            if kit::disclosure(
                ui,
                &p,
                "Planner",
                self.state.pane == Some(BarPane::Planner),
                self.state.planner_status.is_some(),
                false,
            )
            .on_hover_text(
                "Let a second model plan the steps and check the results (uses extra Codex quota)",
            )
            .clicked()
            {
                self.toggle_pane(ctx, BarPane::Planner);
            }
        });
    }

    /// Below the composer: the status line and — only while a session runs — how to stop it.
    pub(super) fn ask_footer_ui(&mut self, ui: &mut egui::Ui, now: Instant) {
        let p = self.palette;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = kit::GAP;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.state.is_active() {
                    let stop_hint = if self.state.wake_word {
                        let wake_cfg = self.state.base_opts.wake_config();
                        format!(
                            "Press Esc twice or say “{}” to stop",
                            wake_cfg.primary_stop_phrase()
                        )
                    } else {
                        "Press Esc twice to stop".to_owned()
                    };
                    ui.label(RichText::new(stop_hint).size(kit::CAPTION).color(p.faint));
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let status = self.status_text(now).unwrap_or_default();
                    ui.add(egui::Label::new(status).truncate());
                });
            });
        });
    }

    /// Plain-language settings first; the full editor under "Advanced settings".
    fn settings_section_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, now: Instant) {
        let p = self.palette;
        let wake_cfg = self.state.base_opts.wake_config();
        let wake_hint = format!(
            "Say “{}” to start and “{}” to stop. Listening stays on this computer.",
            wake_cfg.primary_start_phrase(),
            wake_cfg.primary_stop_phrase()
        );
        let sizes: Vec<(u16, String)> = crate::config::UI_SCALES
            .iter()
            .map(|&percent| (percent, format!("{percent}%")))
            .collect();
        let sizes: Vec<(u16, &str)> = sizes
            .iter()
            .map(|(percent, label)| (*percent, label.as_str()))
            .collect();
        let mut save = false;
        let s = &mut self.state.settings;

        kit::group(ui, &p, "Appearance", |ui| {
            kit::row(
                ui,
                &p,
                true,
                "Text size",
                "Bigger text and controls everywhere.",
                |ui| save |= kit::choice(ui, &p, &mut s.ui_scale, &sizes),
            );
            kit::row(
                ui,
                &p,
                false,
                "Theme",
                "Light is the cream look with colour tiles; Dark is its night version.",
                |ui| {
                    save |= kit::choice(
                        ui,
                        &p,
                        &mut s.bar_theme,
                        &[(BarTheme::Light, "Light"), (BarTheme::Dark, "Dark")],
                    );
                },
            );
        });

        kit::group(ui, &p, "Voice", |ui| {
            kit::row(
                ui,
                &p,
                true,
                "Microphone on at start",
                "Listen as soon as a session starts. Mute any time with the mic button.",
                |ui| save |= kit::switch(ui, &p, &mut s.mic, "Microphone on at start").changed(),
            );
            kit::row(ui, &p, false, "Wake word", &wake_hint, |ui| {
                save |= kit::switch(ui, &p, &mut s.wake_enabled, "Wake word").changed();
            });
            kit::row(
                ui,
                &p,
                false,
                "Speak replies aloud",
                "Play Skydive's voice through your speakers.",
                |ui| {
                    save |= kit::switch(ui, &p, &mut s.play_audio, "Speak replies aloud").changed()
                },
            );
        });

        kit::group(ui, &p, "Screen and control", |ui| {
            kit::row(
                ui,
                &p,
                true,
                "Draw answers on screen",
                "Arrows, boxes and notes over your apps — you can click straight through them.",
                |ui| {
                    save |= kit::switch(ui, &p, &mut s.overlay, "Draw answers on screen").changed()
                },
            );
            kit::row(
                ui,
                &p,
                false,
                "Answers stay on screen",
                "Until next keeps the last answer, so a follow-up has its context.",
                |ui| {
                    save |= kit::choice(
                        ui,
                        &p,
                        &mut s.answers,
                        &[
                            (AnswerLifetime::Auto, "Auto"),
                            (AnswerLifetime::NextAnswer, "Until next"),
                            (AnswerLifetime::Keep, "Always"),
                        ],
                    );
                },
            );
            kit::row(
                ui,
                &p,
                false,
                "Connect when SikaDive opens",
                "Start a session as soon as the window appears.",
                |ui| {
                    save |= kit::switch(ui, &p, &mut s.auto_connect, "Connect when SikaDive opens")
                        .changed()
                },
            );
            kit::row(
                ui,
                &p,
                false,
                "Keep running in the tray",
                "Closing the window hides it to the tray instead of quitting.",
                |ui| {
                    save |= kit::switch(ui, &p, &mut s.close_to_tray, "Keep running in the tray")
                        .changed()
                },
            );
        });

        ui.add_space(2.0);
        let open = self.advanced_settings_open;
        ui.horizontal(|ui| {
            if kit::disclosure(ui, &p, "Advanced settings", open, false, false)
                .on_hover_text(
                    "Session options and instructions, reasoning, frame rate, devices, wake tuning, local actions, planner and checks",
                )
                .clicked()
            {
                self.advanced_settings_open = !open;
                self.reveal_advanced = !open;
            }
            if !open {
                ui.label(
                    RichText::new("Session options, instructions, devices, planner, checks")
                        .size(kit::CAPTION)
                        .color(p.faint),
                );
            }
        });

        if save {
            self.save_settings_now(ctx);
        }
        if self.advanced_settings_open {
            if self.state.settings.tab == SettingsTab::Account {
                self.state.settings.tab = SettingsTab::General;
            }
            if std::mem::take(&mut self.reveal_advanced) {
                ui.scroll_to_cursor(Some(Align::TOP));
            }
            self.session_advanced_ui(ui, ctx, now);
            self.settings_ui(ui, ctx, now);
        }
    }

    fn account_section_ui(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Status").size(kit::LABEL).color(p.muted));
            if self.auth_badge_ui(ui).is_none() {
                ui.label(RichText::new("Checking…").size(kit::LABEL).color(p.faint));
            }
        });
        kit::card(ui, &p, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 7.0);
            self.settings_account_tab(ui, &p);
        });
    }

    fn help_section_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = self.palette;
        let mut test_drawings = false;
        let mut run_checks = false;
        kit::group(ui, &p, "Staying in control", |ui| {
            kit::row(
                ui,
                &p,
                true,
                "Stop everything",
                "Press Esc twice while SikaDive is focused: the session ends, held keys and buttons are released and drawings clear.",
                |ui| {
                    ui.label(
                        RichText::new("Esc Esc")
                            .size(kit::LABEL)
                            .strong()
                            .color(p.text),
                    );
                },
            );
            kit::row(
                ui,
                &p,
                false,
                "What is shared",
                "Only during a session: the window or screen you pick in your desktop's share dialog, your microphone if it is on, and what you type.",
                |_| {},
            );
            kit::row(
                ui,
                &p,
                false,
                "Let the AI click and type",
                "Allow remote control in the share dialog when you connect. Leave it off to get answers and drawings only.",
                |_| {},
            );
            kit::row(
                ui,
                &p,
                false,
                "Internet use",
                "Nothing is sent until you connect. A session uploads your screen as video — up to about 3 Mbps while it changes. The dark tile on Ask shows the total.",
                |_| {},
            );
        });
        kit::group(ui, &p, "Check that it works", |ui| {
            kit::row(
                ui,
                &p,
                true,
                "Try the drawings",
                "Draw a sample box and label on your screen — no account or network needed.",
                |ui| {
                    test_drawings =
                        kit::tool_button(ui, &p, "Test drawings", self.state.overlay).clicked();
                },
            );
            kit::row(
                ui,
                &p,
                false,
                "Check this computer",
                "Look for missing tools, screen-sharing support and account problems.",
                |ui| run_checks = kit::tool_button(ui, &p, "Run checks", true).clicked(),
            );
        });
        if self.overlay_extension_missing() {
            kit::notice(
                ui,
                &p,
                "On GNOME, drawings need the overlay add-on: run “sikadive --install-gnome-extension” once, then sign out and back in.",
            );
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            kit::link(ui, &p, "User guide", GUIDE_URL);
            kit::link(ui, &p, "Report a problem", ISSUES_URL);
            kit::link(ui, &p, "sikasio.com", SIKASIO_URL);
        });
        ui.label(
            RichText::new(format!(
                "SikaDive {} by Sikasio · based on Freefall · MIT licence · not affiliated with OpenAI",
                env!("CARGO_PKG_VERSION")
            ))
            .size(kit::CAPTION)
            .color(p.faint),
        );

        if test_drawings {
            self.dispatch(BarAction::TestOverlay {
                overlay: self.state.overlay,
            });
        }
        if run_checks {
            self.state.settings.tab = SettingsTab::Diagnostics;
            self.advanced_settings_open = true;
            self.set_pane(ctx, Some(BarPane::Settings));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn panes_opened_elsewhere_land_in_their_section() {
        let general = SettingsTab::General;
        assert_eq!(
            NavSection::for_pane(BarPane::Context, general),
            NavSection::Settings
        );
        assert_eq!(
            NavSection::for_pane(BarPane::Planner, general),
            NavSection::Settings
        );
        assert_eq!(
            NavSection::for_pane(BarPane::Log, general),
            NavSection::Activity
        );
        assert_eq!(
            NavSection::for_pane(BarPane::Settings, general),
            NavSection::Settings
        );
        assert_eq!(
            NavSection::for_pane(BarPane::Settings, SettingsTab::Diagnostics),
            NavSection::Settings
        );
        assert_eq!(
            NavSection::for_pane(BarPane::Settings, SettingsTab::Account),
            NavSection::Account
        );
        assert_eq!(NavSection::ALL[0], NavSection::default());
    }

    #[test]
    fn sections_open_their_pane_and_settings_tab() {
        let mut state = BarState::new(Options::parse_from(["freefall", "--bar"]));
        state.show_section(NavSection::Account);
        assert_eq!(state.pane, Some(BarPane::Settings));
        assert_eq!(state.settings.tab, SettingsTab::Account);
        state.show_section(NavSection::Settings);
        assert_eq!(state.settings.tab, SettingsTab::General);
        state.show_section(NavSection::Activity);
        assert_eq!(state.pane, Some(BarPane::Log));
        // The planner and session instructions stay open under Settings, not under Ask.
        state.pane = Some(BarPane::Planner);
        state.show_section(NavSection::Settings);
        assert_eq!(state.pane, Some(BarPane::Planner));
        state.show_section(NavSection::Ask);
        assert_eq!(state.pane, None);
        state.show_section(NavSection::Help);
        assert_eq!((state.nav, state.pane), (NavSection::Help, None));
        assert_eq!(
            NavSection::from_name(" settings "),
            Some(NavSection::Settings)
        );
        assert_eq!(NavSection::from_name("nope"), None);
    }

    #[test]
    fn network_usage_counts_a_session_and_keeps_its_total_afterwards() {
        let mut usage = NetworkUsage::default();
        assert_eq!((usage.total(), usage.live), (0, false));

        usage.start();
        let t0 = Instant::now();
        usage.record(100_000, 10_000, t0);
        assert_eq!((usage.up_bps, usage.down_bps), (0.0, 0.0));
        usage.record(350_000, 20_000, t0 + Duration::from_secs(1));
        assert_eq!(usage.up_bps, 2_000_000.0);
        assert_eq!(usage.down_bps, 80_000.0);
        assert_eq!(usage.total(), 370_000);
        assert!(usage.live);

        usage.stop();
        assert_eq!(
            (usage.total(), usage.live, usage.up_bps),
            (370_000, false, 0.0)
        );

        // The next session starts from zero.
        usage.start();
        assert_eq!((usage.total(), usage.live), (0, true));
    }

    #[test]
    fn session_network_reports_reach_the_bar_only_while_a_session_runs() {
        let mut state = BarState::new(Options::parse_from(["freefall", "--bar"]));
        state.apply_event(SessionEvent::Network {
            sent: 5,
            received: 5,
        });
        assert_eq!(state.network.total(), 0);

        state.apply_event(SessionEvent::State(ConnectionState::Connecting));
        state.apply_event(SessionEvent::State(ConnectionState::Connected));
        state.apply_event(SessionEvent::Network {
            sent: 2_000_000,
            received: 100_000,
        });
        assert_eq!(state.network.total(), 2_100_000);
        assert!(state.network.live);

        state.apply_event(SessionEvent::State(ConnectionState::Disconnected));
        assert_eq!(state.network.total(), 2_100_000);
        assert!(!state.network.live);
    }

    #[test]
    fn a_new_connection_is_told_what_was_said_before() {
        let mut state = BarState::new(Options::parse_from(["freefall", "--bar"]));
        // Nothing said yet: the notes pass through untouched.
        assert_eq!(state.context_with_recap(None, false), None);
        assert_eq!(
            state
                .context_with_recap(Some("Be brief.".into()), false)
                .as_deref(),
            Some("Be brief.")
        );

        state.push_log(LogKind::User, "You: Why does line 19 fail?");
        state.apply_event(SessionEvent::Reply(
            "The name is   speed,\nnot sped.".into(),
        ));
        state.push_log(LogKind::Status, "Disconnected");
        state.push_log(LogKind::User, "You: Fix it for me");

        // The question travelling with this connection is left out; notes come first.
        let context = state
            .context_with_recap(Some("Be brief.".into()), true)
            .expect("recap");
        assert!(context.starts_with("Be brief.\n\nEarlier in this conversation"));
        assert!(context.ends_with(
            "\nThe user typed: Why does line 19 fail?\nYou answered: The name is speed, not sped."
        ));
        assert!(!context.contains("Fix it for me") && !context.contains("Disconnected"));
        // Without a new question, every turn is history.
        let all = state.context_with_recap(None, false).expect("recap");
        assert!(all.ends_with("\nThe user typed: Fix it for me"));

        // Only the newest turns travel, each cut to a sensible length.
        for i in 0..20 {
            state.apply_event(SessionEvent::Reply(format!(
                "answer {i} {}",
                "x".repeat(900)
            )));
        }
        let long = state.context_with_recap(None, false).expect("recap");
        assert_eq!(long.matches("\nYou answered: ").count(), RECAP_TURNS);
        assert!(long.contains("answer 19") && !long.contains("answer 11 "));
        assert!(long.len() < 4000);
    }

    #[test]
    fn byte_and_rate_formats_read_naturally() {
        assert_eq!(format_bytes(0), "0 KB");
        assert_eq!(format_bytes(512 * 1024), "512 KB");
        assert_eq!(format_bytes(13 * 1024 * 1024), "13.0 MB");
        assert_eq!(format_bytes(1288490188), "1.20 GB");
        assert_eq!(format_rate(64_000.0), "64 kbps");
        assert_eq!(format_rate(1_100_000.0), "1.1 Mbps");
    }
}
