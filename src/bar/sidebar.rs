//! SikaDive (Option H): the expanded bar as a small sidebar app. A left rail lists the
//! sections — Ask, Activity, Settings, Account and Help — above the usage card and Connect,
//! and the chosen section fills the right. Every part is built from the UI kit (`kit.rs`).
use super::*;

/// Width of the left rail, in UI points.
const RAIL_WIDTH: f32 = 160.0;
/// Gap between the rail and the section, in UI points.
const RAIL_GAP: f32 = 30.0;
const NAV_ROW_HEIGHT: f32 = 40.0;
/// The panel's inner margin in the expanded bar; the rail background reaches the panel edge.
const PANEL_MARGIN: Vec2 = Vec2::new(16.0, 12.0);
/// The full-width Connect / Stop / Sign in button at the foot of the rail.
const RAIL_BUTTON: ButtonSpec = ButtonSpec {
    min_width: RAIL_WIDTH,
    ..kit::CTA
};
/// Height of the conversation before it stretches to end level with the rail.
const CONVERSATION_MIN_HEIGHT: f32 = 132.0;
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

    /// The section that shows a pane opened from elsewhere (a badge, the planner, a shortcut).
    pub fn for_pane(pane: BarPane, tab: SettingsTab) -> Self {
        match pane {
            BarPane::Context | BarPane::Planner => Self::Ask,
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
            NavSection::Ask => self
                .pane
                .filter(|pane| matches!(pane, BarPane::Context | BarPane::Planner)),
            NavSection::Activity => Some(BarPane::Log),
            NavSection::Settings => {
                if self.settings.tab == SettingsTab::Account {
                    self.settings.tab = SettingsTab::General;
                }
                Some(BarPane::Settings)
            }
            NavSection::Account => {
                self.settings.tab = SettingsTab::Account;
                Some(BarPane::Settings)
            }
            NavSection::Help => None,
        };
    }
}

fn rail_fill(p: &Palette) -> Color32 {
    if p.dark {
        mix(p.panel, p.input, 0.7)
    } else {
        mix(p.panel, p.surface, 0.7)
    }
}

/// Small line icons drawn as shapes, so they never depend on an emoji font being installed.
fn paint_nav_icon(painter: &egui::Painter, section: NavSection, c: Pos2, color: Color32) {
    let stroke = Stroke::new(1.6, color);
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
    let fill = if selected {
        p.accent_bg
    } else if response.hovered() {
        mix(rail_fill(p), p.surface, 0.9)
    } else {
        Color32::TRANSPARENT
    };
    let text_color = if selected { p.accent } else { p.text };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(kit::CONTROL_RADIUS), fill);
    paint_nav_icon(
        painter,
        section,
        Pos2::new(rect.left() + 20.0, rect.center().y),
        text_color,
    );
    painter.text(
        Pos2::new(rect.left() + 40.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        section.label(),
        FontId::proportional(15.0),
        text_color,
    );
    if let Some((text, color)) = badge {
        if text.is_empty() {
            painter.circle_filled(Pos2::new(rect.right() - 14.0, rect.center().y), 4.0, color);
        } else {
            painter.text(
                Pos2::new(rect.right() - 12.0, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                text,
                FontId::proportional(kit::CAPTION),
                color,
            );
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
                ui.spacing_mut().item_spacing = Vec2::new(kit::GAP, 10.0);
                self.section_header_ui(ui, ctx);
                // Whatever needs an answer shows in every section, not only in Ask.
                if self.state.pending_confirm.is_some() {
                    self.confirm_banner_ui(ui);
                }
                if self.state.sign_in.is_visible() {
                    self.sign_in_panel_ui(ui, ctx, now);
                }
                match self.state.nav {
                    NavSection::Ask => self.ask_section_ui(ui, ctx, now),
                    NavSection::Activity => self.log_drawer_ui(ui, ctx, now),
                    NavSection::Settings => self.settings_section_ui(ui, ctx, now),
                    NavSection::Account => self.account_section_ui(ui),
                    NavSection::Help => self.help_section_ui(ui, ctx),
                }
            });
            (rail.response.rect, section.response.rect.height())
        });
        let (mut rail_rect, section_height) = row.inner;

        // Balance the two columns. A taller section pushes the rail's foot down; a shorter
        // one lets the conversation (Ask) or the log (Activity) grow to end level with it.
        let fills = matches!(self.state.nav, NavSection::Ask | NavSection::Activity);
        let fill = if fills {
            (self.section_fill + self.rail_natural_height - section_height).max(0.0)
        } else {
            0.0
        };
        if (fill - self.section_fill).abs() > 0.5
            || (section_height - self.section_height).abs() > 0.5
        {
            self.section_fill = fill;
            self.section_height = section_height;
            ctx.request_repaint();
        }

        // The rail background runs to the panel's left, top and bottom edges (inside its border).
        rail_rect.max.y = row.response.rect.max.y;
        let bg = egui::Rect::from_min_max(
            rail_rect.min - PANEL_MARGIN + Vec2::splat(1.0),
            Pos2::new(
                rail_rect.max.x + RAIL_GAP / 2.0,
                rail_rect.max.y + PANEL_MARGIN.y - 1.0,
            ),
        );
        let corner = PANEL_RADIUS.saturating_sub(1);
        ui.painter().set(
            rail_bg,
            egui::Shape::rect_filled(
                bg,
                CornerRadius {
                    nw: corner,
                    sw: corner,
                    ne: 0,
                    se: 0,
                },
                rail_fill(&p),
            ),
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
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.add_space(2.0);
        let wordmark = ui.add(
            egui::Image::new(self.active_wordmark())
                .max_height(34.0)
                .max_width(RAIL_WIDTH)
                .alt_text("SikaDive")
                .sense(Sense::drag()),
        );
        if wordmark.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        ui.add_space(14.0);
        for section in NavSection::ALL {
            let badge = match section {
                NavSection::Activity if !self.state.logs.is_empty() => {
                    Some((self.state.logs.len().to_string(), p.muted))
                }
                NavSection::Account if self.state.needs_sign_in() => Some((String::new(), p.amber)),
                _ => None,
            };
            if nav_item(ui, &p, section, self.state.nav == section, badge)
                .on_hover_text(section.hint())
                .clicked()
            {
                self.open_section(ctx, section);
            }
        }

        // Foot of the rail: the usage card and the one main action, pinned to the bottom.
        let used = ui.cursor().top() - top;
        self.rail_natural_height = used + 16.0 + self.rail_foot_height;
        ui.add_space((self.section_height - used - self.rail_foot_height).max(16.0));
        let foot_top = ui.cursor().top();
        self.usage_card_ui(ui);
        let session = primary_session_button(ui, &p, &self.state, RAIL_BUTTON);
        if session.clicked()
            && self.state.connection == ConnectionState::Disconnected
            && !self.state.needs_sign_in()
            && !self.state.sign_in.is_in_progress()
        {
            // Connecting from another section lands on the conversation.
            self.open_section(ctx, NavSection::Ask);
        }
        self.on_session_button(&session);
        let foot = session.rect.bottom() - foot_top;
        if (foot - self.rail_foot_height).abs() > 0.5 {
            self.rail_foot_height = foot;
            ctx.request_repaint();
        }
    }

    /// What this account and this session have used: Codex quota and internet data.
    fn usage_card_ui(&self, ui: &mut egui::Ui) {
        let p = self.palette;
        let account = self.state.diagnostics.report.as_ref().map(|r| &r.account);
        let network = self.state.network;
        let card = Frame::new()
            .fill(p.surface)
            .corner_radius(CornerRadius::same(kit::CARD_RADIUS))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 6.0;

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
                        kit::key_value(ui, &p, "Codex", &value, color);
                        let fill = if limit {
                            p.red
                        } else if used >= 80 {
                            p.amber
                        } else {
                            p.accent
                        };
                        kit::meter(ui, &p, used.min(100) as f32 / 100.0, fill);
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
            });
        let plan = account
            .and_then(|a| a.plan_type.as_deref())
            .unwrap_or("ChatGPT");
        card.response.on_hover_text(format!(
            "Codex: quota used on your {plan} plan.\n\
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
        ));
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
                        .size(kit::TITLE)
                        .strong()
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
        self.window_controls(ui, ctx, false);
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
        let min_height = CONVERSATION_MIN_HEIGHT + self.section_fill;
        let bubble_width = (ui.available_width() * 0.78).max(120.0);
        let (empty_title, empty_body) = self.conversation_empty_text();
        let mut suggestion = None;
        kit::well(ui, &p, min_height, |ui| {
            if turns.is_empty() {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.label(
                    RichText::new(empty_title)
                        .size(kit::BODY + 1.0)
                        .strong()
                        .color(p.text),
                );
                ui.add(
                    egui::Label::new(RichText::new(empty_body).size(kit::LABEL).color(p.muted))
                        .wrap(),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Try asking")
                        .size(kit::CAPTION)
                        .color(p.faint),
                );
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(kit::GAP);
                    for text in SUGGESTIONS {
                        if kit::tool_button(ui, &p, text, true)
                            .on_hover_text("Put this question in the box below")
                            .clicked()
                        {
                            suggestion = Some(text);
                        }
                    }
                });
                return;
            }
            ScrollArea::vertical()
                .id_salt("sikadive_conversation")
                .max_height(CONVERSATION_MAX_HEIGHT.max(min_height))
                .stick_to_bottom(true)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for (mine, text) in &turns {
                        let layout = if *mine {
                            Layout::right_to_left(Align::TOP)
                        } else {
                            Layout::left_to_right(Align::TOP)
                        };
                        ui.with_layout(layout, |ui| {
                            Frame::new()
                                .fill(if *mine { p.surface } else { p.accent_bg })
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
        if let Some(text) = suggestion {
            self.state.prompt_draft = text.to_owned();
            self.focus_prompt = true;
        }
    }

    fn conversation_empty_text(&self) -> (&'static str, &'static str) {
        match self.state.connection {
            ConnectionState::Connected => (
                "Listening — ask away",
                "Speak, or type your question below. Answers are spoken and drawn on your screen.",
            ),
            ConnectionState::Connecting => (
                "Connecting…",
                "Choose the window or screen to share in your desktop's dialog.",
            ),
            ConnectionState::Demo => (
                "Test drawing on your screen",
                "This is what an answer looks like. You can click straight through it.",
            ),
            ConnectionState::Disconnected if self.state.needs_sign_in() => (
                "Sign in to get started",
                "SikaDive uses your own ChatGPT account. Press Sign in on the left.",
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
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = kit::GAP;
                let can_send = !self.state.prompt_draft.trim().is_empty();
                let send = kit::primary_button(ui, &p, "Send", can_send);
                let hint = if self.state.is_active() {
                    "Type a question…"
                } else {
                    "Type a question — Enter connects and sends it"
                };
                self.prompt_field(ui, hint, send.clicked());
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

            // Drawing tools sit at the right edge when they fit on this line.
            const CLEAR: &str = "Clear drawings";
            let live_overlay = self.state.live_overlay;
            let mut tools_width = kit::button_width(ui, CLEAR, kit::CONTROL);
            if live_overlay.is_some() {
                tools_width += kit::CONTROL_HEIGHT + kit::GAP;
            }
            let spare = ui.available_size_before_wrap().x - tools_width - 1.0;
            if spare > 0.0 {
                ui.add_space(spare);
            }
            if let Some(visible) = live_overlay {
                let (tint, hint) = if visible {
                    (p.off_tint(), "Hide the drawings without erasing them")
                } else {
                    (p.warning_tint(), "Show the hidden drawings")
                };
                let eye = button(ui, "", tint, Lead::Eye { visible }, true, kit::ICON)
                    .on_hover_text(hint);
                if eye.clicked()
                    && let Some(action) = self.state.toggle_overlay_visibility()
                {
                    self.dispatch(action);
                }
            }
            if kit::tool_button(ui, &p, CLEAR, true)
                .on_hover_text("Erase everything SikaDive has drawn on your screen")
                .clicked()
            {
                self.dispatch(BarAction::ClearOverlay);
            }
        });

        if self.state.overlay && self.overlay_extension_missing() {
            kit::notice(
                ui,
                &p,
                "Drawings cannot appear yet: the GNOME overlay add-on is not active. Run “sikadive --install-gnome-extension” once, then sign out and back in.",
            );
        }
    }

    /// GNOME draws the overlay through a Shell extension; the last check found it inactive.
    fn overlay_extension_missing(&self) -> bool {
        self.state
            .diagnostics
            .report
            .as_ref()
            .and_then(|report| report.check("System & Display", "gnome-overlay-ext"))
            .is_some_and(|check| !matches!(check.severity, ProbeSeverity::Ok))
    }

    /// Below the options: the two panes that open under Ask, the status line, and — only
    /// while a session runs — how to stop it.
    pub(super) fn ask_footer_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, now: Instant) {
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
                "Dark matches the Sikasio look; Light suits bright rooms.",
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
                    "Reasoning, frame rate, devices, wake tuning, local actions, planner and checks",
                )
                .clicked()
            {
                self.advanced_settings_open = !open;
            }
            if !open {
                ui.label(
                    RichText::new("Reasoning, devices, actions, planner, checks")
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
                "Nothing is sent until you connect. A session uploads your screen as video — up to about 3 Mbps while it changes. The card on the left shows the total.",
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
            NavSection::Ask
        );
        assert_eq!(
            NavSection::for_pane(BarPane::Planner, general),
            NavSection::Ask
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
        state.pane = Some(BarPane::Planner);
        state.show_section(NavSection::Ask);
        assert_eq!(state.pane, Some(BarPane::Planner));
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
