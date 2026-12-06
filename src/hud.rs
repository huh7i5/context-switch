//! Pure White Dynamic Island & Wide 2-Column Bento Apple Card HUD in egui/eframe.

use crate::engine::ContextEngine;
use crate::i18n::UiStrings;
use crate::models::{truncate_chars, EnrichedSession, SnapshotPayload, Status};
use crate::server::open_url_in_browser;
use crate::source_icons::source_brand;
use crate::store::HudPatch;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame,
    Layout, Margin, PointerButton, Pos2, Rect, RichText, ScrollArea, Sense, Shadow, Stroke,
    StrokeKind, TextEdit, Vec2, ViewportBuilder, ViewportCommand, ViewportId,
};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const SHADOW_PAD_X: f32 = 20.0;
const SHADOW_PAD_TOP: f32 = 10.0;
const SHADOW_PAD_BOTTOM: f32 = 22.0;

const ISLAND_HEIGHT: f32 = 40.0;
const PANEL_WIDTH: f32 = 812.0;
const PANEL_HEIGHT: f32 = 456.0;
const PREFS_EXTRA_H: f32 = 94.0;
const MAX_CARDS_DEFAULT: usize = 20;

#[derive(Clone, Copy)]
pub struct ThemePalette {
    pub surface: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub card_border: Color32,
    pub win_border: Color32,
    pub divider: Color32,
    pub control: Color32,
    pub control_border: Color32,
    pub control_hover: Color32,
    pub segment_bg: Color32,
    pub segment_active: Color32,
    pub text: Color32,
    pub text_sec: Color32,
    pub muted: Color32,
    pub dim: Color32,
    pub run: Color32,
    pub run_halo: Color32,
    pub run_fg: Color32,
    pub wait: Color32,
    pub wait_halo: Color32,
    pub wait_fg: Color32,
    pub wait_bg: Color32,
    pub wait_border: Color32,
    pub err: Color32,
    pub err_halo: Color32,
    pub err_fg: Color32,
    pub overdue_bg: Color32,
    pub overdue_fg: Color32,
    pub pin_bg: Color32,
    pub pin_fg: Color32,
    pub note_bg: Color32,
    pub note_border: Color32,
    pub note_badge_bg: Color32,
    pub note_badge_fg: Color32,
    pub idle_dot: Color32,
    pub shadow: Color32,
    pub tooltip_shadow: Color32,
}

impl ThemePalette {
    pub fn light() -> Self {
        Self {
            surface: Color32::from_rgb(255, 255, 255),
            panel: Color32::from_rgb(238, 241, 246),
            card: Color32::from_rgb(255, 255, 255),
            card_border: Color32::from_rgb(221, 226, 236),
            win_border: Color32::from_rgb(209, 215, 226),
            divider: Color32::from_rgb(226, 230, 238),
            control: Color32::from_rgb(247, 249, 252),
            control_border: Color32::from_rgb(214, 220, 231),
            control_hover: Color32::from_rgb(233, 237, 245),
            segment_bg: Color32::from_rgb(224, 228, 236),
            segment_active: Color32::from_rgb(255, 255, 255),
            text: Color32::from_rgb(29, 29, 31),
            text_sec: Color32::from_rgb(78, 82, 91),
            muted: Color32::from_rgb(110, 115, 125),
            dim: Color32::from_rgb(142, 147, 157),
            run: Color32::from_rgb(52, 199, 89),
            run_halo: Color32::from_rgb(204, 245, 216),
            run_fg: Color32::from_rgb(21, 128, 61),
            wait: Color32::from_rgb(0, 122, 255),
            wait_halo: Color32::from_rgb(207, 228, 255),
            wait_fg: Color32::from_rgb(0, 94, 203),
            wait_bg: Color32::from_rgb(229, 241, 255),
            wait_border: Color32::from_rgb(184, 215, 255),
            err: Color32::from_rgb(255, 59, 48),
            err_halo: Color32::from_rgb(250, 212, 210),
            err_fg: Color32::from_rgb(215, 0, 21),
            overdue_bg: Color32::from_rgb(255, 236, 235),
            overdue_fg: Color32::from_rgb(215, 0, 21),
            pin_bg: Color32::from_rgb(236, 238, 248),
            pin_fg: Color32::from_rgb(67, 56, 202),
            note_bg: Color32::from_rgb(232, 240, 250),
            note_border: Color32::from_rgb(210, 223, 239),
            note_badge_bg: Color32::from_rgb(30, 64, 175),
            note_badge_fg: Color32::from_rgb(255, 255, 255),
            idle_dot: Color32::from_rgb(174, 179, 188),
            shadow: Color32::from_rgba_unmultiplied(15, 23, 42, 34),
            tooltip_shadow: Color32::from_rgba_unmultiplied(15, 23, 42, 42),
        }
    }

    pub fn dark() -> Self {
        Self {
            surface: Color32::from_rgb(21, 23, 28),
            panel: Color32::from_rgb(27, 30, 37),
            card: Color32::from_rgb(36, 40, 50),
            card_border: Color32::from_rgb(51, 56, 69),
            win_border: Color32::from_rgb(56, 61, 75),
            divider: Color32::from_rgb(42, 46, 56),
            control: Color32::from_rgb(42, 46, 56),
            control_border: Color32::from_rgb(60, 66, 80),
            control_hover: Color32::from_rgb(55, 60, 74),
            segment_bg: Color32::from_rgb(33, 36, 45),
            segment_active: Color32::from_rgb(54, 59, 73),
            text: Color32::from_rgb(245, 245, 247),
            text_sec: Color32::from_rgb(179, 183, 194),
            muted: Color32::from_rgb(142, 147, 158),
            dim: Color32::from_rgb(109, 114, 126),
            run: Color32::from_rgb(48, 209, 88),
            run_halo: Color32::from_rgb(21, 58, 34),
            run_fg: Color32::from_rgb(91, 227, 125),
            wait: Color32::from_rgb(10, 132, 255),
            wait_halo: Color32::from_rgb(19, 46, 77),
            wait_fg: Color32::from_rgb(100, 181, 255),
            wait_bg: Color32::from_rgb(23, 46, 74),
            wait_border: Color32::from_rgb(37, 74, 117),
            err: Color32::from_rgb(255, 69, 58),
            err_halo: Color32::from_rgb(62, 24, 24),
            err_fg: Color32::from_rgb(255, 133, 125),
            overdue_bg: Color32::from_rgb(59, 28, 31),
            overdue_fg: Color32::from_rgb(255, 133, 125),
            pin_bg: Color32::from_rgb(38, 42, 66),
            pin_fg: Color32::from_rgb(165, 180, 252),
            note_bg: Color32::from_rgb(29, 39, 54),
            note_border: Color32::from_rgb(42, 57, 79),
            note_badge_bg: Color32::from_rgb(37, 99, 235),
            note_badge_fg: Color32::from_rgb(255, 255, 255),
            idle_dot: Color32::from_rgb(92, 96, 107),
            shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 110),
            tooltip_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 125),
        }
    }
}

fn format_age(updated_at: f64, server_time: f64) -> String {
    let diff = (server_time - updated_at).max(0.0) as u64;
    if diff < 60 {
        "<1m".into()
    } else if diff < 3600 {
        format!("{}m", diff / 60)
    } else if diff < 86400 {
        format!("{}h", diff / 3600)
    } else {
        format!("{}d", diff / 86400)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StatusFilter {
    All,
    Waiting,
    Running,
    Pinned,
}

struct HoverDotInfo {
    title: String,
    status: Status,
    dot_center_screen_x: f32,
    capsule_bottom_screen_y: f32,
}

enum CardAction {
    Ack(String, f64),
    TogglePin(String),
    ToggleNote(String),
    SaveNote(String, String),
    CopyHandoff(String, String),
    OpenFolder(String),
    ToggleHide(String),
}

pub struct FloatingHudApp {
    engine: ContextEngine,
    url: String,
    theme: String,
    expanded: bool,
    always_on_top: bool,
    status_filter: StatusFilter,
    source_filter: String,
    show_hidden: bool,
    show_prefs: bool,
    show_all_cards: bool,
    stale_buf: String,
    editing_notes: HashSet<String>,
    just_opened_note: Option<String>,
    note_drafts: std::collections::HashMap<String, String>,
    wake_flag: Arc<AtomicBool>,
    hover_dot: Option<HoverDotInfo>,
    status_banner: Option<(String, Instant)>,
    last_outer_pos: Option<Pos2>,
    last_vp_size: Vec2,
    pending_reposync: bool,
    context_menu_open: bool,
}

impl FloatingHudApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        engine: ContextEngine,
        url: String,
        wake_flag: Arc<AtomicBool>,
    ) -> Self {
        configure_fonts(&cc.egui_ctx);
        let cfg = engine.store.snapshot();
        let theme = if cfg.hud.theme == "dark" {
            "dark".to_string()
        } else {
            "light".to_string()
        };
        let expanded = cfg.hud.expanded;
        let stale_buf = cfg.settings.stale_minutes.to_string();

        let repaint_ctx = cc.egui_ctx.clone();
        engine.register_repaint(Arc::new(move || repaint_ctx.request_repaint()));

        let init_vp = viewport_dims_for(expanded, false, &engine.get_snapshot());
        Self {
            engine,
            url,
            theme,
            expanded,
            always_on_top: true,
            status_filter: StatusFilter::All,
            source_filter: "all".into(),
            show_hidden: false,
            show_prefs: false,
            show_all_cards: false,
            stale_buf,
            editing_notes: HashSet::new(),
            just_opened_note: None,
            note_drafts: std::collections::HashMap::new(),
            wake_flag,
            hover_dot: None,
            status_banner: None,
            last_outer_pos: None,
            last_vp_size: init_vp,
            pending_reposync: false,
            context_menu_open: false,
        }
    }

    fn pal(&self) -> ThemePalette {
        if self.theme == "dark" {
            ThemePalette::dark()
        } else {
            ThemePalette::light()
        }
    }

    fn show_banner(&mut self, msg: impl Into<String>) {
        self.status_banner = Some((msg.into(), Instant::now()));
    }

    fn sync_viewport_geometry(&mut self, ctx: &egui::Context, snap: &SnapshotPayload) {
        let target = viewport_dims_for(self.expanded, self.show_prefs, snap);
        if (target.x - self.last_vp_size.x).abs() > 1.0 || (target.y - self.last_vp_size.y).abs() > 1.0 {
            let old_w = self.last_vp_size.x;
            let cur_rect = ctx.input(|i| i.viewport().outer_rect);
            let mon_size = ctx.input(|i| i.viewport().monitor_size);

            if let Some(rect) = cur_rect {
                let center_x = rect.min.x + old_w * 0.5;
                let mut new_x = (center_x - target.x * 0.5).max(4.0);
                let mut new_y = rect.min.y.max(4.0);
                if let Some(mon) = mon_size {
                    new_x = new_x.min((mon.x - target.x - 4.0).max(4.0));
                    new_y = new_y.min((mon.y - target.y - 32.0).max(4.0));
                }
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(Pos2::new(new_x, new_y)));
                self.engine.store.update_hud(HudPatch {
                    x: Some(Some(new_x.round() as i32)),
                    y: Some(Some(new_y.round() as i32)),
                    ..Default::default()
                });
                self.last_outer_pos = Some(Pos2::new(new_x, new_y));
            }
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(target));
            self.last_vp_size = target;
        }
    }

    fn toggle_expanded(&mut self, ctx: &egui::Context, snap: &SnapshotPayload, force: Option<bool>) {
        let target = force.unwrap_or(!self.expanded);
        if target == self.expanded {
            return;
        }
        self.expanded = target;
        if !self.expanded {
            self.hover_dot = None;
            self.show_prefs = false;
        }
        self.engine.store.update_hud(HudPatch {
            expanded: Some(self.expanded),
            ..Default::default()
        });
        self.sync_viewport_geometry(ctx, snap);
        ctx.request_repaint();
    }

    fn toggle_theme(&mut self) {
        self.theme = if self.theme == "light" {
            "dark".into()
        } else {
            "light".into()
        };
        self.engine.store.update_hud(HudPatch {
            theme: Some(self.theme.clone()),
            ..Default::default()
        });
    }

    fn cycle_source_filter(&mut self) {
        let order = ["all", "antigravity", "claude", "codex", "git", "webhook"];
        let idx = order
            .iter()
            .position(|&s| s == self.source_filter)
            .map(|i| (i + 1) % order.len())
            .unwrap_or(0);
        self.source_filter = order[idx].to_string();
        self.show_all_cards = false;
    }

    fn ack_all(&mut self, snap: &SnapshotPayload) {
        let pairs: Vec<(String, f64)> = snap
            .sessions
            .iter()
            .filter(|s| s.status == Status::Waiting && !s.hidden)
            .map(|s| (s.id.clone(), s.updated_at))
            .collect();
        self.engine.store.ack_many(&pairs);
        self.engine.poll_once(None, false);
    }

    fn pick_and_watch_repo(&mut self) {
        if let Some(folder) = rfd::FileDialog::new()
            .set_title("Select Git repository folder to watch")
            .pick_folder()
        {
            let name = folder
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("repo")
                .to_string();
            self.engine.store.add_repo(&folder.to_string_lossy());
            self.engine.poll_once(None, false);
            self.show_banner(format!("Watching: {name}"));
        }
    }

    fn render_collapsed_island(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, snap: &SnapshotPayload) {
        let pal = self.pal();
        let avail = ui.available_rect_before_wrap();
        let pill_w = (avail.width() - SHADOW_PAD_X * 2.0).max(260.0);
        let pill_rect = Rect::from_min_size(
            Pos2::new(avail.min.x + SHADOW_PAD_X, avail.min.y + SHADOW_PAD_TOP),
            Vec2::new(pill_w, ISLAND_HEIGHT),
        );

        let painter = ui.painter();
        let pill_rounding = CornerRadius::same((ISLAND_HEIGHT * 0.5) as u8);
        painter.add(Shadow {
            offset: [0, 6],
            blur: 16,
            spread: 0,
            color: pal.shadow,
        }.as_shape(pill_rect, pill_rounding));
        painter.rect_filled(pill_rect, pill_rounding, pal.surface);
        painter.rect_stroke(
            pill_rect,
            pill_rounding,
            Stroke::new(1.0, pal.win_border),
            StrokeKind::Inside,
        );

        // Make capsule body draggable; clicks expand into the 2-column Bento panel.
        let drag_resp = ui.interact(
            pill_rect,
            ui.scope_id().with("island_drag_surface"),
            Sense::click_and_drag(),
        );
        if drag_resp.drag_started_by(PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }

        let mut active: Vec<&EnrichedSession> = snap
            .sessions
            .iter()
            .filter(|s| !s.hidden && matches!(s.status, Status::Running | Status::Waiting | Status::Error))
            .collect();
        active.sort_by(|a, b| {
            let prio = |st: Status| match st {
                Status::Running => 0,
                Status::Waiting => 1,
                Status::Error => 2,
                Status::Idle => 3,
            };
            prio(a.status)
                .cmp(&prio(b.status))
                .then_with(|| b.updated_at.total_cmp(&a.updated_at))
        });

        let pointer_pos = ctx.input(|i| i.pointer.hover_pos());
        let outer_origin = ctx.input(|i| i.viewport().outer_rect).map(|r| r.min).unwrap_or(Pos2::ZERO);
        let mut hovered: Option<HoverDotInfo> = None;

        let cy = pill_rect.center().y;
        let mut x = pill_rect.min.x + 16.0;
        if active.is_empty() {
            painter.circle_filled(Pos2::new(x + 5.0, cy), 5.0, pal.idle_dot);
            x += 18.0;
        } else {
            let max_dots = 7;
            let overflow = active.len().saturating_sub(max_dots);
            for s in active.iter().take(max_dots) {
                let (core, halo) = match s.status {
                    Status::Running => (pal.run, pal.run_halo),
                    Status::Waiting => (pal.wait, pal.wait_halo),
                    Status::Error => (pal.err, pal.err_halo),
                    Status::Idle => (pal.idle_dot, Color32::TRANSPARENT),
                };
                let dot_center = Pos2::new(x + 7.0, cy);
                if halo != Color32::TRANSPARENT {
                    painter.circle_filled(dot_center, 7.5, halo);
                }
                painter.circle_filled(dot_center, 4.8, core);

                let hit_rect = Rect::from_center_size(dot_center, Vec2::splat(18.0));
                if let Some(pp) = pointer_pos {
                    if hit_rect.contains(pp) {
                        hovered = Some(HoverDotInfo {
                            title: s.title.clone(),
                            status: s.status,
                            dot_center_screen_x: outer_origin.x + dot_center.x - pill_rect.min.x + SHADOW_PAD_X,
                            capsule_bottom_screen_y: outer_origin.y + pill_rect.max.y + 4.0,
                        });
                    }
                }
                x += 19.0;
            }
            if overflow > 0 {
                painter.text(
                    Pos2::new(x + 4.0, cy),
                    egui::Align2::LEFT_CENTER,
                    format!("+{overflow}"),
                    FontId::proportional(11.0),
                    pal.muted,
                );
                x += 22.0;
            }
        }

        // Right circular chevron button
        let chev_center = Pos2::new(pill_rect.max.x - 20.0, cy);
        let chev_rect = Rect::from_center_size(chev_center, Vec2::splat(24.0));
        let chev_hovered = pointer_pos.is_some_and(|p| chev_rect.contains(p));
        painter.circle_filled(
            chev_center,
            11.0,
            if chev_hovered { pal.control_hover } else { pal.control },
        );
        draw_chevron(painter, chev_center, false, pal.muted);

        // Status summary text (kept clean & jitter-free while dot tooltip floats outside)
        let summary_txt = island_summary_text(snap);
        let summary_col = if active.is_empty() { pal.muted } else { pal.text };
        painter.text(
            Pos2::new(x + 4.0, cy),
            egui::Align2::LEFT_CENTER,
            summary_txt,
            FontId::proportional(13.0),
            summary_col,
        );

        self.hover_dot = hovered;
        if let Some(tip) = &self.hover_dot {
            self.render_hover_tooltip_viewport(ctx, tip);
        }

        if drag_resp.clicked() {
            self.toggle_expanded(ctx, snap, Some(true));
        }
        drag_resp.context_menu(|ui| self.render_context_menu(ui, ctx, snap));
    }

    fn render_hover_tooltip_viewport(&self, ctx: &egui::Context, tip: &HoverDotInfo) {
        let pal = self.pal();
        let short = truncate_chars(&tip.title, 22);
        let st_lbl = match tip.status {
            Status::Running => "Run",
            Status::Waiting => "Wait",
            Status::Error => "Err",
            Status::Idle => "Idle",
        };
        let label = format!("{short}  ·  {st_lbl}");
        let est_w = (label.chars().count() as f32 * 7.2 + 34.0).clamp(110.0, 260.0);
        let vp_w = est_w + 16.0;
        let vp_h = 38.0;
        let vp_x = tip.dot_center_screen_x - vp_w * 0.5;
        let vp_y = tip.capsule_bottom_screen_y;

        let builder = ViewportBuilder::default()
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_mouse_passthrough(true)
            .with_taskbar(false)
            .with_inner_size([vp_w, vp_h])
            .with_position([vp_x, vp_y]);

        ctx.show_viewport_immediate(
            ViewportId::from_hash_of("cs_dot_tooltip_vp"),
            builder,
            |ui, _class| {
                let rect = Rect::from_min_size(Pos2::new(8.0, 4.0), Vec2::new(est_w, 24.0));
                let p = ui.painter();
                let r = CornerRadius::same(12);
                p.add(Shadow {
                    offset: [0, 3],
                    blur: 8,
                    spread: 0,
                    color: pal.tooltip_shadow,
                }.as_shape(rect, r));
                p.rect_filled(rect, r, pal.surface);
                p.rect_stroke(rect, r, Stroke::new(1.0, pal.win_border), StrokeKind::Inside);

                let dot_col = match tip.status {
                    Status::Running => pal.run,
                    Status::Waiting => pal.wait,
                    Status::Error => pal.err,
                    Status::Idle => pal.idle_dot,
                };
                p.circle_filled(Pos2::new(rect.min.x + 12.0, rect.center().y), 3.6, dot_col);
                p.text(
                    Pos2::new(rect.min.x + 21.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    &label,
                    FontId::proportional(11.5),
                    pal.text,
                );
            },
        );
    }

    fn render_expanded_panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, snap: &SnapshotPayload) {
        let pal = self.pal();
        let avail = ui.available_rect_before_wrap();
        let panel_w = (avail.width() - SHADOW_PAD_X * 2.0).max(PANEL_WIDTH);
        let panel_h = (avail.height() - SHADOW_PAD_TOP - SHADOW_PAD_BOTTOM).max(PANEL_HEIGHT);
        let panel_rect = Rect::from_min_size(
            Pos2::new(avail.min.x + SHADOW_PAD_X, avail.min.y + SHADOW_PAD_TOP),
            Vec2::new(panel_w, panel_h),
        );

        let painter = ui.painter();
        let win_round = CornerRadius::same(16);
        painter.add(Shadow {
            offset: [0, 10],
            blur: 22,
            spread: 0,
            color: pal.shadow,
        }.as_shape(panel_rect, win_round));
        painter.rect_filled(panel_rect, win_round, pal.panel);

        // Header strip (white rounded top)
        let header_h = 42.0;
        let header_rect = Rect::from_min_size(panel_rect.min, Vec2::new(panel_w, header_h));
        painter.rect_filled(
            header_rect,
            CornerRadius { nw: 16, ne: 16, sw: 0, se: 0 },
            pal.surface,
        );

        // Footer strip (white rounded bottom)
        let footer_h = 30.0;
        let footer_rect = Rect::from_min_size(
            Pos2::new(panel_rect.min.x, panel_rect.max.y - footer_h),
            Vec2::new(panel_w, footer_h),
        );
        painter.rect_filled(
            footer_rect,
            CornerRadius { nw: 0, ne: 0, sw: 16, se: 16 },
            pal.surface,
        );

        // Dividers & outer 1px border
        painter.line_segment(
            [Pos2::new(panel_rect.min.x, header_rect.max.y), Pos2::new(panel_rect.max.x, header_rect.max.y)],
            Stroke::new(1.0, pal.divider),
        );
        painter.line_segment(
            [Pos2::new(panel_rect.min.x, footer_rect.min.y), Pos2::new(panel_rect.max.x, footer_rect.min.y)],
            Stroke::new(1.0, pal.divider),
        );
        let border_col = if snap.counts.error > 0 { pal.err } else { pal.win_border };
        painter.rect_stroke(panel_rect, win_round, Stroke::new(1.0, border_col), StrokeKind::Inside);

        // Header interactive content & drag
        let drag_header_rect = Rect::from_min_size(header_rect.min, Vec2::new(panel_w - 46.0, header_h));
        let h_drag = ui.interact(drag_header_rect, ui.scope_id().with("hdr_drag"), Sense::click_and_drag());
        if h_drag.drag_started_by(PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if h_drag.double_clicked() {
            self.toggle_expanded(ctx, snap, Some(false));
        }
        h_drag.context_menu(|ui| self.render_context_menu(ui, ctx, snap));

        let mut hx = header_rect.min.x + 16.0;
        let hy = header_rect.center().y;
        painter.circle_filled(
            Pos2::new(hx + 4.0, hy),
            4.5,
            if snap.counts.running > 0 { pal.run } else { pal.idle_dot },
        );
        hx += 14.0;
        let run_galley = painter.layout_no_wrap(
            format!("RUN {}", snap.counts.running),
            FontId::proportional(12.5),
            if snap.counts.running > 0 { pal.run_fg } else { pal.dim },
        );
        let run_w = run_galley.size().x;
        painter.galley(Pos2::new(hx, hy - run_galley.size().y * 0.5), run_galley, pal.text);
        hx += run_w + 14.0;

        painter.circle_filled(
            Pos2::new(hx + 4.0, hy),
            4.5,
            if snap.counts.waiting > 0 { pal.wait } else { pal.idle_dot },
        );
        hx += 14.0;
        let wait_galley = painter.layout_no_wrap(
            format!("WAIT {}", snap.counts.waiting),
            FontId::proportional(12.5),
            if snap.counts.waiting > 0 { pal.wait_fg } else { pal.dim },
        );
        let wait_w = wait_galley.size().x;
        painter.galley(Pos2::new(hx, hy - wait_galley.size().y * 0.5), wait_galley, pal.text);
        hx += wait_w + 12.0;

        if snap.counts.error > 0 {
            painter.circle_filled(Pos2::new(hx + 4.0, hy), 4.5, pal.err);
            hx += 14.0;
            let err_galley = painter.layout_no_wrap(
                format!("ERR {}", snap.counts.error),
                FontId::proportional(12.5),
                pal.err_fg,
            );
            let err_w = err_galley.size().x;
            painter.galley(Pos2::new(hx, hy - err_galley.size().y * 0.5), err_galley, pal.text);
            hx += err_w + 12.0;
        }

        let focus_title = snap
            .sessions
            .iter()
            .find(|s| !s.hidden && matches!(s.status, Status::Error | Status::Waiting | Status::Running))
            .map(|s| truncate_chars(&s.title, 34))
            .unwrap_or_else(|| "All clear".into());
        painter.text(
            Pos2::new(hx, hy),
            egui::Align2::LEFT_CENTER,
            format!("·   {focus_title}"),
            FontId::proportional(12.5),
            pal.text,
        );

        // Collapse button
        let col_center = Pos2::new(header_rect.max.x - 22.0, hy);
        let col_rect = Rect::from_center_size(col_center, Vec2::splat(26.0));
        let col_resp = ui.interact(col_rect, ui.scope_id().with("collapse_btn"), Sense::click());
        painter.circle_filled(
            col_center,
            11.0,
            if col_resp.hovered() { pal.control_hover } else { pal.control },
        );
        draw_chevron(painter, col_center, true, pal.muted);
        if col_resp.clicked() {
            self.toggle_expanded(ctx, snap, Some(false));
        }

        // Body content container between header & footer
        let body_rect = Rect::from_min_max(
            Pos2::new(panel_rect.min.x + 14.0, header_rect.max.y + 8.0),
            Pos2::new(panel_rect.max.x - 14.0, footer_rect.min.y - 6.0),
        );

        let mut pending_actions: Vec<CardAction> = Vec::new();
        let mut trigger_ack_all = false;
        let mut trigger_pick_repo = false;
        let mut trigger_toggle_prefs = false;

        ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
            // Toolbar row
            ui.horizontal(|ui| {
                ui.set_height(30.0);
                // Left segmented pill filter
                Frame::new()
                    .fill(pal.segment_bg)
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(Margin::symmetric(3, 3))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        let tabs = [
                            (StatusFilter::All, "All"),
                            (StatusFilter::Waiting, "Wait"),
                            (StatusFilter::Running, "Run"),
                            (StatusFilter::Pinned, "Pin"),
                        ];
                        for (tab, label) in tabs {
                            let active = self.status_filter == tab;
                            let btn = egui::Button::new(
                                RichText::new(label)
                                    .size(12.0)
                                    .color(if active { pal.text } else { pal.muted }),
                            )
                            .fill(if active { pal.segment_active } else { Color32::TRANSPARENT })
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(11))
                            .min_size(Vec2::new(42.0, 22.0));
                            if ui.add(btn).clicked() {
                                self.status_filter = tab;
                                self.show_all_cards = false;
                            }
                        }
                    });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let tr = UiStrings::for_lang(&snap.settings.language);
                    let prefs_btn = pill_action_button(
                        ui,
                        tr.prefs,
                        self.show_prefs,
                        pal,
                    );
                    if prefs_btn.clicked() {
                        trigger_toggle_prefs = true;
                    }
                    if pill_action_button(ui, tr.add_repo, false, pal).clicked() {
                        trigger_pick_repo = true;
                    }
                    let ack_has_pending = snap.counts.waiting > 0;
                    let ack_btn = egui::Button::new(
                        RichText::new(tr.ack_all)
                            .size(12.0)
                            .color(if ack_has_pending { pal.wait_fg } else { pal.text_sec }),
                    )
                    .fill(if ack_has_pending { pal.wait_bg } else { pal.control })
                    .stroke(Stroke::new(
                        1.0,
                        if ack_has_pending { pal.wait_border } else { pal.control_border },
                    ))
                    .corner_radius(CornerRadius::same(14))
                    .min_size(Vec2::new(60.0, 26.0));
                    if ui.add(ack_btn).clicked() {
                        trigger_ack_all = true;
                    }
                });
            });

            ui.add_space(6.0);

            if self.show_prefs {
                self.render_prefs_drawer(ui, snap, pal);
                ui.add_space(6.0);
            }

            // Two-column bento masonry ScrollArea
            let filtered = self.filtered_sessions(&snap.sessions);
            let cap = if self.show_all_cards {
                filtered.len()
            } else {
                MAX_CARDS_DEFAULT.min(filtered.len())
            };
            let overflow = filtered.len().saturating_sub(cap);
            let visible = &filtered[..cap];

            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if visible.is_empty() {
                        let tr = UiStrings::for_lang(&snap.settings.language);
                        ui.add_space(48.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(tr.empty_cards)
                                    .size(13.0)
                                    .color(pal.muted),
                            );
                        });
                        return;
                    }

                    let mut left_cards: Vec<&EnrichedSession> = Vec::new();
                    let mut right_cards: Vec<&EnrichedSession> = Vec::new();
                    let mut left_h: f32 = 0.0;
                    let mut right_h: f32 = 0.0;

                    for s in visible {
                        let est = estimate_card_height(s, self.editing_notes.contains(&s.id));
                        if left_h <= right_h {
                            left_cards.push(s);
                            left_h += est + 10.0;
                        } else {
                            right_cards.push(s);
                            right_h += est + 10.0;
                        }
                    }

                    let col_w = ((ui.available_width() - 12.0) * 0.5).floor();
                    ui.columns(2, |cols| {
                        cols[0].set_min_width(col_w);
                        cols[1].set_min_width(col_w);
                        cols[0].spacing_mut().item_spacing.y = 10.0;
                        cols[1].spacing_mut().item_spacing.y = 10.0;

                        for s in left_cards {
                            self.render_session_card(
                                &mut cols[0],
                                s,
                                snap.server_time,
                                snap.settings.stale_minutes,
                                pal,
                                &mut pending_actions,
                            );
                        }
                        for s in right_cards {
                            self.render_session_card(
                                &mut cols[1],
                                s,
                                snap.server_time,
                                snap.settings.stale_minutes,
                                pal,
                                &mut pending_actions,
                            );
                        }
                    });

                    if overflow > 0 {
                        ui.add_space(6.0);
                        ui.vertical_centered(|ui| {
                            let more = egui::Button::new(
                                RichText::new(format!("Show {overflow} more"))
                                    .size(12.0)
                                    .color(pal.text_sec),
                            )
                            .fill(pal.control)
                            .stroke(Stroke::new(1.0, pal.control_border))
                            .corner_radius(CornerRadius::same(13));
                            if ui.add(more).clicked() {
                                self.show_all_cards = true;
                            }
                        });
                    }
                });
        });

        // Footer interactive bar
        ui.scope_builder(egui::UiBuilder::new().max_rect(footer_rect.shrink2(Vec2::new(14.0, 2.0))), |ui| {
            ui.horizontal_centered(|ui| {
                let banner_msg = self.status_banner.as_ref().and_then(|(msg, ts)| {
                    if ts.elapsed() < Duration::from_secs(3) {
                        Some(msg.as_str())
                    } else {
                        None
                    }
                });
                if let Some(msg) = banner_msg {
                    ui.label(RichText::new(msg).size(11.5).color(pal.wait_fg));
                } else {
                    ui.label(RichText::new("Dynamic Island").size(11.5).color(pal.dim));
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    if footer_link(ui, "Quit", pal.muted).clicked() {
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                    if footer_link(ui, "Web", pal.muted).clicked() {
                        let sep = if self.url.contains('?') { '&' } else { '?' };
                        open_url_in_browser(&format!("{}{}theme={}", self.url, sep, self.theme));
                    }
                    let theme_lbl = if self.theme == "light" { "Dark" } else { "Light" };
                    if footer_link(ui, theme_lbl, pal.muted).clicked() {
                        self.toggle_theme();
                    }
                    let src_lbl = if self.source_filter == "all" {
                        "Source: All".to_string()
                    } else {
                        format!("Source: {}", source_brand(&self.source_filter).label)
                    };
                    if footer_link(ui, &src_lbl, pal.text_sec).clicked() {
                        self.cycle_source_filter();
                    }
                });
            });
        });

        if trigger_ack_all {
            self.ack_all(snap);
        }
        if trigger_pick_repo {
            self.pick_and_watch_repo();
        }
        if trigger_toggle_prefs {
            self.show_prefs = !self.show_prefs;
            if self.show_prefs {
                self.stale_buf = snap.settings.stale_minutes.to_string();
            }
            self.sync_viewport_geometry(ctx, snap);
        }

        for act in pending_actions {
            match act {
                CardAction::Ack(sid, ts) => {
                    self.engine.store.ack(&sid, ts);
                    self.engine.poll_once(None, false);
                }
                CardAction::TogglePin(sid) => {
                    self.engine.store.toggle_pin(&sid, None);
                    self.engine.poll_once(None, false);
                }
                CardAction::ToggleNote(sid) => {
                    if !self.editing_notes.remove(&sid) {
                        let existing = snap
                            .sessions
                            .iter()
                            .find(|x| x.id == sid)
                            .map(|x| x.note.clone())
                            .unwrap_or_default();
                        self.note_drafts.insert(sid.clone(), existing);
                        self.editing_notes.insert(sid.clone());
                        self.just_opened_note = Some(sid);
                    } else if self.just_opened_note.as_deref() == Some(sid.as_str()) {
                        self.just_opened_note = None;
                    }
                }
                CardAction::SaveNote(sid, val) => {
                    let clean = val.trim().to_string();
                    self.engine.store.set_note(&sid, &clean);
                    self.editing_notes.remove(&sid);
                    self.engine.poll_once(None, false);
                    if !clean.is_empty() {
                        self.show_banner("Saved NEXT parking note");
                    }
                }
                CardAction::CopyHandoff(sid, title) => {
                    if let Some(txt) = self.engine.build_handoff_text(&sid) {
                        ctx.copy_text(txt);
                        self.show_banner(format!("Copied handoff: {}", truncate_chars(&title, 24)));
                    }
                }
                CardAction::OpenFolder(path) => {
                    crate::server::open_local_folder(&path);
                }
                CardAction::ToggleHide(sid) => {
                    self.engine.store.toggle_hide(&sid, None);
                    self.engine.poll_once(None, false);
                }
            }
        }
    }

    fn render_prefs_drawer(&mut self, ui: &mut egui::Ui, snap: &SnapshotPayload, pal: ThemePalette) {
        let tr = UiStrings::for_lang(&snap.settings.language);
        Frame::new()
            .fill(pal.card)
            .stroke(Stroke::new(1.0, pal.card_border))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr.stale_label).size(11.5).color(pal.text_sec));
                    let resp = ui.add_sized(
                        [38.0, 20.0],
                        TextEdit::singleline(&mut self.stale_buf),
                    );
                    if (resp.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter)))
                        && resp.changed()
                    {
                        if let Ok(mins) = self.stale_buf.trim().parse::<i64>() {
                            let patch = crate::store::SettingsPatch {
                                stale_minutes: Some(mins),
                                ..Default::default()
                            };
                            self.engine.store.update_settings(&patch);
                            self.engine.poll_once(None, false);
                        }
                    }

                    let mut sound = snap.settings.sound;
                    if ui.checkbox(&mut sound, RichText::new(tr.sound_label).size(11.5).color(pal.text_sec)).changed() {
                        self.engine.store.update_settings(&crate::store::SettingsPatch {
                            sound: Some(sound),
                            ..Default::default()
                        });
                        self.engine.poll_once(None, false);
                    }
                    let mut toast = snap.settings.toast;
                    if ui.checkbox(&mut toast, RichText::new(tr.alerts_label).size(11.5).color(pal.text_sec)).changed() {
                        self.engine.store.update_settings(&crate::store::SettingsPatch {
                            toast: Some(toast),
                            ..Default::default()
                        });
                        self.engine.poll_once(None, false);
                    }
                    let mut sub = snap.settings.show_subagents;
                    if ui.checkbox(&mut sub, RichText::new(tr.subagents_label).size(11.5).color(pal.text_sec)).changed() {
                        self.engine.store.update_settings(&crate::store::SettingsPatch {
                            show_subagents: Some(sub),
                            ..Default::default()
                        });
                        self.engine.poll_once(None, false);
                    }
                    if ui.checkbox(&mut self.show_hidden, RichText::new(tr.hidden_label).size(11.5).color(pal.text_sec)).changed() {
                        self.pending_reposync = true;
                    }
                });

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr.opacity_label).size(11.5).color(pal.text_sec));
                    let mut op = snap.settings.opacity;
                    if ui.add(egui::Slider::new(&mut op, 45..=100).suffix("%")).changed() {
                        self.engine.store.update_settings(&crate::store::SettingsPatch {
                            opacity: Some(op),
                            ..Default::default()
                        });
                        self.engine.poll_once(None, false);
                    }
                    ui.add_space(12.0);
                    ui.label(RichText::new(tr.language_label).size(11.5).color(pal.text_sec));
                    for (code, lbl) in [("en", "EN"), ("zh-CN", "简体中文")] {
                        let active = snap.settings.language == code;
                        if ui.selectable_label(active, RichText::new(lbl).size(11.5)).clicked() {
                            self.engine.store.update_settings(&crate::store::SettingsPatch {
                                language: Some(code.to_string()),
                                ..Default::default()
                            });
                            self.engine.poll_once(None, false);
                        }
                    }
                });

                if !snap.watched_repos.is_empty() {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(tr.repos_prefix).size(11.0).color(pal.dim));
                        for rp in &snap.watched_repos {
                            let short = PathBuf::from(rp)
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or(rp)
                                .to_string();
                            let chip = egui::Button::new(
                                RichText::new(format!("{short}  x")).size(11.0).color(pal.text_sec),
                            )
                            .fill(pal.control)
                            .stroke(Stroke::new(1.0, pal.control_border))
                            .corner_radius(CornerRadius::same(8));
                            if ui.add(chip).clicked() {
                                self.engine.store.remove_repo(rp);
                                self.engine.poll_once(None, false);
                            }
                        }
                    });
                }
            });
    }

    fn render_session_card(
        &mut self,
        ui: &mut egui::Ui,
        s: &EnrichedSession,
        server_time: f64,
        stale_min: i64,
        pal: ThemePalette,
        actions: &mut Vec<CardAction>,
    ) {
        let editing = self.editing_notes.contains(&s.id);
        let show_note = !s.note.is_empty() || editing;
        let is_err = s.status == Status::Error;
        let card_border = if is_err { pal.err } else { pal.card_border };

        Frame::new()
            .fill(pal.card)
            .stroke(Stroke::new(1.0, card_border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::symmetric(14, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                // Row 1: Dot + Title (+ Age inline if waiting) + Right Ack button / Age
                ui.horizontal(|ui| {
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                    let c = dot_rect.center();
                    let (core, halo) = match s.status {
                        Status::Running => (pal.run, pal.run_halo),
                        Status::Waiting => (pal.wait, pal.wait_halo),
                        Status::Error => (pal.err, pal.err_halo),
                        Status::Idle => (pal.idle_dot, Color32::TRANSPARENT),
                    };
                    if halo != Color32::TRANSPARENT {
                        ui.painter().circle_filled(c, 7.0, halo);
                    }
                    ui.painter().circle_filled(c, 4.3, core);

                    let title_max = if s.status == Status::Waiting { 26 } else { 32 };
                    let title_str = truncate_chars(&s.title, title_max);
                    let title_col = if s.status == Status::Idle { pal.text_sec } else { pal.text };
                    ui.label(RichText::new(title_str).size(13.5).strong().color(title_col));

                    let age_txt = format_age(s.updated_at, server_time);
                    if s.status == Status::Waiting {
                        ui.label(RichText::new(&age_txt).size(11.5).color(pal.dim));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let ack_btn = egui::Button::new(
                                RichText::new("Ack").size(11.5).strong().color(pal.wait_fg),
                            )
                            .fill(pal.wait_bg)
                            .stroke(Stroke::new(1.0, pal.wait_border))
                            .corner_radius(CornerRadius::same(8))
                            .min_size(Vec2::new(42.0, 22.0));
                            if ui.add(ack_btn).clicked() {
                                actions.push(CardAction::Ack(s.id.clone(), s.updated_at));
                            }
                        });
                    } else {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(age_txt).size(11.5).color(pal.dim));
                        });
                    }
                });

                ui.add_space(3.0);

                // Row 2: Summary indented cleanly under title
                ui.horizontal(|ui| {
                    ui.add_space(22.0);
                    let prog_txt = if s.progress.is_empty() { "-" } else { &s.progress };
                    let sum_col = if s.status == Status::Idle { pal.muted } else { pal.text_sec };
                    ui.add(
                        egui::Label::new(RichText::new(prog_txt).size(12.0).color(sum_col)).wrap(),
                    );
                });

                // Row 3: Optional NEXT Note strip
                if show_note {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.add_space(22.0);
                        Frame::new()
                            .fill(pal.note_bg)
                            .stroke(Stroke::new(1.0, pal.note_border))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    Frame::new()
                                        .fill(pal.note_badge_bg)
                                        .corner_radius(CornerRadius::same(5))
                                        .inner_margin(Margin::symmetric(6, 2))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new("NEXT")
                                                    .size(10.0)
                                                    .strong()
                                                    .color(pal.note_badge_fg),
                                            );
                                        });
                                    ui.add_space(4.0);
                                    if editing {
                                        let draft = self.note_drafts.entry(s.id.clone()).or_insert_with(|| s.note.clone());
                                        let ed = ui.add(
                                            TextEdit::singleline(draft)
                                                .hint_text("Next step...")
                                                .desired_width(ui.available_width())
                                                .frame(Frame::NONE),
                                        );
                                        if self.just_opened_note.as_deref() == Some(s.id.as_str()) {
                                            ed.request_focus();
                                            self.just_opened_note = None;
                                        }
                                        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                                        if enter || ed.lost_focus() {
                                            actions.push(CardAction::SaveNote(s.id.clone(), draft.clone()));
                                        }
                                    } else {
                                        let note_resp = ui.add(
                                            egui::Label::new(
                                                RichText::new(truncate_chars(&s.note, 46))
                                                    .size(11.5)
                                                    .color(pal.text),
                                            )
                                            .sense(Sense::click()),
                                        );
                                        if note_resp.clicked() {
                                            actions.push(CardAction::ToggleNote(s.id.clone()));
                                        }
                                    }
                                });
                            });
                    });
                }

                ui.add_space(8.0);

                // Row 4: Micro pills (left) + Subtle action links (right)
                ui.horizontal(|ui| {
                    ui.add_space(22.0);
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let brand = source_brand(&s.source);
                    let (src_bg, src_fg) = if self.theme != "light" {
                        (brand.dark_pill_bg, brand.dark_pill_fg)
                    } else {
                        (brand.light_pill_bg, brand.light_pill_fg)
                    };
                    let pill_bg = Color32::from_rgb(((src_bg >> 16) & 0xFF) as u8, ((src_bg >> 8) & 0xFF) as u8, (src_bg & 0xFF) as u8);
                    let pill_fg = Color32::from_rgb(((src_fg >> 16) & 0xFF) as u8, ((src_fg >> 8) & 0xFF) as u8, (src_fg & 0xFF) as u8);
                    micro_pill(ui, brand.label, pill_bg, pill_fg);
                    if s.overdue {
                        micro_pill(ui, &format!("{stale_min}m+"), pal.overdue_bg, pal.overdue_fg);
                    }
                    if s.pinned {
                        micro_pill(ui, "Pinned", pal.pin_bg, pal.pin_fg);
                    }
                    if let Some(cost) = s.meta.get("cost_usd").and_then(|v| v.as_f64()) {
                        micro_pill(ui, &format!("${cost:.2}"), pal.segment_bg, pal.muted);
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let hide_lbl = if s.hidden { "Show" } else { "Hide" };
                        if subtle_action(ui, hide_lbl, pal).clicked() {
                            actions.push(CardAction::ToggleHide(s.id.clone()));
                        }
                        if let Some(wp) = &s.workspace_path {
                            if subtle_action(ui, "Open", pal).clicked() {
                                actions.push(CardAction::OpenFolder(wp.clone()));
                            }
                        }
                        if subtle_action(ui, "Copy", pal).clicked() {
                            actions.push(CardAction::CopyHandoff(s.id.clone(), s.title.clone()));
                        }
                        if subtle_action(ui, "Note", pal).clicked() {
                            actions.push(CardAction::ToggleNote(s.id.clone()));
                        }
                        let pin_lbl = if s.pinned { "Unpin" } else { "Pin" };
                        if subtle_action(ui, pin_lbl, pal).clicked() {
                            actions.push(CardAction::TogglePin(s.id.clone()));
                        }
                    });
                });
            });
    }

    fn filtered_sessions<'a>(&self, sessions: &'a [EnrichedSession]) -> Vec<&'a EnrichedSession> {
        sessions
            .iter()
            .filter(|s| {
                if !self.show_hidden && s.hidden {
                    return false;
                }
                if self.source_filter != "all" && s.source != self.source_filter {
                    return false;
                }
                match self.status_filter {
                    StatusFilter::All => true,
                    StatusFilter::Waiting => matches!(s.status, Status::Waiting | Status::Error),
                    StatusFilter::Running => s.status == Status::Running,
                    StatusFilter::Pinned => s.pinned,
                }
            })
            .collect()
    }

    fn render_context_menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, snap: &SnapshotPayload) {
        self.context_menu_open = true;
        let toggle_txt = if self.expanded {
            "Collapse to Dynamic Island"
        } else {
            "Expand Desktop Panel"
        };
        if ui.button(toggle_txt).clicked() {
            self.toggle_expanded(ctx, snap, None);
            ui.close();
        }
        if ui.button("Acknowledge All Waiting").clicked() {
            self.ack_all(snap);
            ui.close();
        }
        let theme_txt = if self.theme == "light" {
            "Switch to Dark Mode"
        } else {
            "Switch to White Mode"
        };
        if ui.button(theme_txt).clicked() {
            self.toggle_theme();
            ui.close();
        }
        if ui.button("Toggle Always on Top").clicked() {
            self.always_on_top = !self.always_on_top;
            let level = if self.always_on_top {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            };
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
            ui.close();
        }
        ui.separator();
        if ui.button("Open Web View (Browser)").clicked() {
            let sep = if self.url.contains('?') { '&' } else { '?' };
            open_url_in_browser(&format!("{}{}theme={}", self.url, sep, self.theme));
            ui.close();
        }
        ui.separator();
        if ui.button("Quit").clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            ui.close();
        }
    }
}

impl eframe::App for FloatingHudApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let snap = self.engine.get_snapshot();

        if self.wake_flag.swap(false, Ordering::SeqCst) {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            if !self.expanded {
                self.toggle_expanded(&ctx, &snap, Some(true));
            }
        }

        // Persist outer coordinates automatically whenever window drag ends
        if let Some(rect) = ctx.input(|i| i.viewport().outer_rect) {
            let pos = rect.min;
            if self.last_outer_pos.is_some_and(|prev| (prev - pos).length() > 1.5)
                && !ctx.input(|i| i.pointer.primary_down())
            {
                self.last_outer_pos = Some(pos);
                self.engine.store.update_hud(HudPatch {
                    x: Some(Some(pos.x.round() as i32)),
                    y: Some(Some(pos.y.round() as i32)),
                    ..Default::default()
                });
            } else if self.last_outer_pos.is_none() {
                self.last_outer_pos = Some(pos);
            }
        }

        self.sync_viewport_geometry(&ctx, &snap);

        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| {
                if self.expanded {
                    self.render_expanded_panel(ui, &ctx, &snap);
                } else {
                    self.render_collapsed_island(ui, &ctx, &snap);
                }
            });

        // Keep periodic minute-label updates fresh without busy-looping GPU/CPU
        ctx.request_repaint_after(Duration::from_secs(15));
    }
}

pub fn viewport_dims_for(expanded: bool, show_prefs: bool, snap: &SnapshotPayload) -> Vec2 {
    if expanded {
        let extra = if show_prefs { PREFS_EXTRA_H } else { 0.0 };
        Vec2::new(
            PANEL_WIDTH + SHADOW_PAD_X * 2.0,
            PANEL_HEIGHT + extra + SHADOW_PAD_TOP + SHADOW_PAD_BOTTOM,
        )
    } else {
        let active_n = snap
            .sessions
            .iter()
            .filter(|s| !s.hidden && matches!(s.status, Status::Running | Status::Waiting | Status::Error))
            .count()
            .min(7);
        let txt = island_summary_text(snap);
        let dots_w = if active_n == 0 { 22.0 } else { (active_n as f32) * 19.0 + 10.0 };
        let txt_w = (txt.chars().count() as f32) * 7.2 + 18.0;
        let pill_w = (16.0 + dots_w + txt_w + 36.0).clamp(290.0, 396.0);
        Vec2::new(
            pill_w + SHADOW_PAD_X * 2.0,
            ISLAND_HEIGHT + SHADOW_PAD_TOP + SHADOW_PAD_BOTTOM,
        )
    }
}

fn island_summary_text(snap: &SnapshotPayload) -> String {
    let mut parts = Vec::new();
    if snap.counts.running > 0 {
        parts.push(format!("{} running", snap.counts.running));
    }
    if snap.counts.waiting > 0 {
        parts.push(format!("{} waiting", snap.counts.waiting));
    }
    if snap.counts.error > 0 {
        parts.push(format!("{} error", snap.counts.error));
    }
    if parts.is_empty() {
        "All clear".into()
    } else {
        parts.join("  ·  ")
    }
}

fn estimate_card_height(s: &EnrichedSession, editing: bool) -> f32 {
    let chars = s.progress.chars().count();
    let sum_h = if chars > 48 { 34.0 } else { 20.0 };
    let note_h = if !s.note.is_empty() || editing { 34.0 } else { 0.0 };
    56.0 + sum_h + note_h
}

fn draw_chevron(painter: &egui::Painter, center: Pos2, up: bool, color: Color32) {
    let dy = if up { -2.2 } else { 2.2 };
    let pts = [
        Pos2::new(center.x - 4.0, center.y - dy * 0.5),
        Pos2::new(center.x, center.y + dy * 1.1),
        Pos2::new(center.x + 4.0, center.y - dy * 0.5),
    ];
    painter.line_segment([pts[0], pts[1]], Stroke::new(1.6, color));
    painter.line_segment([pts[1], pts[2]], Stroke::new(1.6, color));
}

fn pill_action_button(
    ui: &mut egui::Ui,
    label: &str,
    active: bool,
    pal: ThemePalette,
) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .size(12.0)
            .color(if active { pal.wait_fg } else { pal.text_sec }),
    )
    .fill(if active { pal.wait_bg } else { pal.control })
    .stroke(Stroke::new(
        1.0,
        if active { pal.wait_border } else { pal.control_border },
    ))
    .corner_radius(CornerRadius::same(14))
    .min_size(Vec2::new(50.0, 26.0));
    ui.add(btn)
}

fn micro_pill(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32) {
    Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).color(fg));
        });
}

fn subtle_action(ui: &mut egui::Ui, label: &str, pal: ThemePalette) -> egui::Response {
    let resp = ui.add(
        egui::Label::new(RichText::new(label).size(11.5).color(pal.muted)).sense(Sense::click()),
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn footer_link(ui: &mut egui::Ui, label: &str, col: Color32) -> egui::Response {
    let resp = ui.add(
        egui::Label::new(RichText::new(label).size(11.5).color(col)).sense(Sense::click()),
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let candidates: &[&str] = if cfg!(windows) {
        &[
            r"C:\Windows\Fonts\segoeui.ttf",
            r"C:\Windows\Fonts\msyh.ttc",
            r"C:\Windows\Fonts\msyh.ttf",
            r"C:\Windows\Fonts\simhei.ttf",
        ]
    } else if cfg!(target_os = "macos") {
        &[
            "/System/Library/Fonts/SFNS.ttf",
            "/System/Library/Fonts/PingFang.ttc",
            "/System/Library/Fonts/STHeiti Light.ttc",
        ]
    } else {
        &[
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/noto/NotoSansSC-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ]
    };

    let mut loaded_keys = Vec::new();
    for (idx, path) in candidates.iter().enumerate() {
        if let Ok(bytes) = std::fs::read(path) {
            let name = format!("sys_font_{idx}");
            fonts
                .font_data
                .insert(name.clone(), Arc::new(FontData::from_owned(bytes)));
            loaded_keys.push(name);
        }
    }
    if !loaded_keys.is_empty() {
        if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
            for (pos, key) in loaded_keys.into_iter().enumerate() {
                prop.insert(pos, key);
            }
        }
        ctx.set_fonts(fonts);
    }
}

pub fn run_hud(engine: ContextEngine, url: String) -> eframe::Result<()> {
    let wake_flag = Arc::new(AtomicBool::new(false));
    let wake_clone = wake_flag.clone();
    engine.register_hud_wake(Arc::new(move || {
        wake_clone.store(true, Ordering::SeqCst);
    }));
    engine.set_has_hud(true);

    let cfg = engine.store.snapshot();
    let snap = engine.get_snapshot();
    let init_size = viewport_dims_for(cfg.hud.expanded, false, &snap);

    let mut vp = ViewportBuilder::default()
        .with_title("ContextSwitch")
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top()
        .with_resizable(false)
        .with_inner_size(init_size);

    if let (Some(x), Some(y)) = (cfg.hud.x, cfg.hud.y) {
        vp = vp.with_position([x as f32, y as f32]);
    } else {
        // Default centered top-screen Dynamic Island position (assuming common primary width; corrected on frame 1)
        vp = vp.with_position([620.0, 6.0]);
    }

    if let Ok(icon) =
        eframe::icon_data::from_png_bytes(include_bytes!("../packaging/assets/context-switch.png"))
    {
        vp = vp.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport: vp,
        renderer: eframe::Renderer::Glow,
        centered: cfg.hud.x.is_none(),
        ..Default::default()
    };

    let res = eframe::run_native(
        "ContextSwitch",
        options,
        Box::new(move |cc| Ok(Box::new(FloatingHudApp::new(cc, engine.clone(), url.clone(), wake_flag)))),
    );
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palettes_have_zero_yellow_and_blue_waiting() {
        for pal in [ThemePalette::light(), ThemePalette::dark()] {
            // Waiting must be blue-dominant (B > R and B >= 200)
            assert!(pal.wait.b() > pal.wait.r() && pal.wait.b() >= 200);
            // Running must be green-dominant
            assert!(pal.run.g() > pal.run.r() && pal.run.g() > pal.run.b());
            // Error & overdue must be red-dominant
            assert!(pal.err.r() > pal.err.g() && pal.err.r() > pal.err.b());
            assert!(pal.overdue_fg.r() > pal.overdue_fg.g());
        }
    }
}
