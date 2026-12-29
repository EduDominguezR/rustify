//! The dedicated top transport and cut-corner panels of Edgerunners.
use super::*;
use appearance::Setting;
use rust_glass::{geometry::lerp, paint::Painter};
use shell::{INSPECTOR_MAX, PAGE_MIN, RAIL, SLIDE};

pub const EDGERUNNERS_SETTINGS: &[Setting] = &[
    Setting::switch("glitch", "Glitch on interaction", true),
    Setting::choice("neon", "Neon intensity", &["Low", "Medium", "High"]),
    Setting::slider("panel-glow", "Panel glow", (0., 100.), 40., "%").note("Adjusts the glow along the transport edge."),
];

const NAV: f32 = 44.;
pub const PAGE_PAD: f32 = 16.;

fn fits_inspector(screen: Rect, width: f32, gap: f32) -> bool {
    screen.width() >= RAIL + PAGE_MIN + width + 4. * gap
}

fn cut(radius: f32) -> Corner {
    Corner::Exact { radius: vec2(radius, radius), power: 1. }
}

pub fn face(p: &mut Painter<'_>, area: Rect, radius: f32, t: css::CustomTheme) {
    let top = t.surface_bg.unwrap_or(Color::BLACK);
    let bottom = t.surface_bg_bottom.unwrap_or(top);
    let border = t.surface_border.unwrap_or(Color::TRANSPARENT);
    let opacity = t.surface_opacity.unwrap_or(1.);
    p.gradient(area, cut(radius), top.fade(opacity), bottom.fade(opacity), vec2(0., 1.));
    p.stroke(area, cut(radius), 1., border.fade(opacity))
}

pub fn segments(control: Segmented<'_>) -> Segmented<'_> {
    if !css::edgerunners() {
        return control;
    }
    let t = css::active();
    let track = t.bg_top.unwrap_or(Color::BLACK);
    let thumb = t.surface_border.unwrap_or(track).lerp(css::edgerunners_selection(), 0.18);
    control.track_color(track).thumb_color(thumb)
}

fn panel(ctx: &mut Context, id: &str, area: Rect, radius: f32, pad: f32, opacity: f32, draw: impl FnOnce(&mut Ui)) {
    let area = area.snap(ctx.pixels_per_point);
    let id = Id::new(("panel", Id::new(id).0));
    let layer = ctx.layer(id, Order::Bar);
    ctx.interact(id.with("block"), area, Rect::EVERYTHING, layer, Sense::Hover);
    let mut ui = Ui::new(ctx, layer, id, area.shrink(pad));
    ui.clip = area;
    ui.opacity = opacity;
    let mut p = ui.painter();
    let mask = p.add_mask(area, cut(radius), false, Default::default());
    face(&mut p, area, radius, css::active());
    ui.mask = mask;
    draw(&mut ui)
}

impl Desk {
    pub fn edgerunners_layout(&mut self, ctx: &mut Context, glow: ImageId) {
        let (s, t) = (ctx.screen, self.look);
        let gap = t.gap;
        background_bleed(ctx, glow, accent_color(), 0.);
        self.theme_picture(ctx);
        self.drop_pane(ctx);
        self.v.library_typing = false;
        if self.v.pane != Pane::None {
            self.v.last_pane = self.v.pane;
        }
        let editing = self.editing_mix();
        let (mix_t, mix_full) = if editing { self.mix_panel_motion(ctx) } else { (0., 0.) };
        let alone = mix_full >= 0.999;
        if std::mem::take(&mut self.v.player_at_once) {
            ctx.set(Id::new("expand"), Spring::new(self.v.expanded as u8 as f32));
        }
        let expand = shell::player_slide(ctx, self.v.expanded);
        let chrome = (1. - 2. * expand).max(0.);
        let shown = chrome * (1. - mix_full);
        let top = if self.v.fullscreen { gap } else { chrome::top_inset(42.) };
        let small = s.width() - 2. * gap < playback::SMALL_BAR;
        let bar = rect(s.left() + gap, top, s.width() - 2. * gap, if small { 104. } else { 84. });
        let nav = rect(bar.left(), bar.bottom() + gap, bar.width(), NAV);
        let y = nav.bottom() + gap;
        let bottom = s.bottom() - gap;

        let open = !editing && self.v.pane != Pane::None;
        let pane = ctx.animate_bool(Id::new("inspector"), open, SLIDE).clamp(0., 1.);
        let max = (s.width() - RAIL - PAGE_MIN - 4. * gap).clamp(t.side.min(INSPECTOR_MAX), INSPECTOR_MAX);
        let width = self.inspector_width(max);
        let dock = fits_inspector(s, width, gap);
        let resize = (open && dock && pane >= 0.999 && expand < 0.001).then(|| self.pull_inspector(ctx, max));
        let width = self.inspector_width(max);
        let inspector_top = lerp(y, top, expand);
        let inspector = rect(s.right() - (width + gap) * pane, inspector_top, width, bottom - inspector_top);
        let side = if dock && pane > 0.001 { width * pane + gap } else { 0. };
        let most = s.width() - PAGE_MIN - 3. * gap;
        let (edge, room) = self.fit_library(ctx, most, (side > 0.).then_some(side), alone || mix_full > 0.001 || self.v.expanded);
        let fold = ctx.animate_bool(Id::new("library-fold"), self.v.rail, SLIDE).clamp(0., 1.);
        let shelf = rect(bar.left(), y, lerp(self.library_width(room), RAIL, fold), bottom - y);
        let mix = self.mix_place(s, shelf.right(), (y, bottom), mix_t, mix_full);
        let mut right = bar.right() - side;
        if editing && mix.docked.left() - shelf.right() - 2. * gap >= PAGE_MIN {
            right = right.min(mix.docked.left() - gap);
        }
        let page = Rect { min: vec2(shelf.right() + gap, y), max: vec2(right, bottom) };
        self.v.floating = [Rect::default(); 5];
        if editing {
            self.v.floating[4] = mix.now;
        } else if !dock && pane > 0.001 {
            self.v.floating[4] = inspector;
        }
        self.dj.anchor = dj::NOWHERE;
        if chrome > 0.001 {
            self.v.floating[0] = bar;
            panel(ctx, "player", bar, t.radius, 0., chrome, |ui| self.player_bar(ui, bar, small));
            let nav_shown = if editing { chrome } else { shown };
            face(&mut ctx.background(), nav, t.radius, css::active());
            self.toolbar(ctx, nav.shrink2(vec2(12., 0.)), nav_shown, 1.);
            self.transport_edge(ctx, bar, nav, chrome);
        }
        if shown > 0.001 && !alone {
            panel(ctx, "library", shelf, t.radius, 0., shown, |ui| {
                if fold > 0.5 { self.rail(ui) } else { self.shelf(ui) }
            });
            self.library_drop_target(ctx, shelf, t.radius);
            face(&mut ctx.background(), page, t.radius, css::active());
            let body = page.shrink2(vec2(PAGE_PAD, 0.));
            self.content(ctx, body, shown, (12., 12.), (12., 12.), (0., 0.), 1., 0.);
        }
        self.v.page_targets = self.v.right_targets.len();
        self.library_edge(ctx, shelf, edge.filter(|_| shown > 0.999), room);
        if expand > 0.001 {
            let stage_right = if open && dock { inspector.left() - gap } else { bar.right() };
            let stage = Rect { min: vec2(bar.left() + PAGE_PAD, top), max: vec2(stage_right - PAGE_PAD, bottom) };
            let mut colors = css::active();
            colors.surface_opacity = Some(colors.surface_opacity.unwrap_or(1.) * expand);
            face(&mut ctx.background(), stage.expand2(vec2(PAGE_PAD, 0.)), t.radius, colors);
            self.stage(ctx, stage, stage, expand);
        }
        if editing && mix_t > 0.001 && expand < 0.999 {
            if !alone && mix_full < 0.001 && mix_t >= 0.999 {
                self.mix_edge(ctx, &mix)
            }
            panel(ctx, "mix-panel", mix.now, t.radius, 0., 1. - expand, |ui| self.mix_panel(ui));
        }
        if pane > 0.001 {
            panel(ctx, "inspector", inspector, t.radius, 16., 1., |ui| self.inspector(ui));
        }
        self.inspector_edge(ctx, inspector, resize, max);
        self.recent_searches(ctx);
        self.library_menu(ctx);
        self.more_menu(ctx, if expand > 0.5 { f32::MAX } else { bar.width() });
        self.key_menu(ctx);
        self.tempo_menu(ctx);
        self.mix_menu(ctx);
        self.leave_mix(ctx)
    }

    fn transport_edge(&self, ctx: &mut Context, bar: Rect, nav: Rect, shown: f32) {
        let neon = match self.extra.theme_choice("neon") {
            "High" => 1.,
            "Medium" => 0.72,
            _ => 0.46,
        };
        let glow = self.extra.theme_number("panel-glow") / 100.;
        let id = Id::new("edgerunners-transport-edge");
        let offset = if self.extra.theme_switch("glitch") && !ctx.theme.reduce_motion {
            if pressed_button(ctx).is_some_and(|r| bar.union(nav).contains(r.center())) {
                ctx.set(id, Spring::new(1.));
            }
            ctx.animate(id, 0., Tuning::new(0.19, 1.)).clamp(0., 1.)
        } else {
            ctx.set(id, Spring::new(0.));
            0.
        };
        let r = self.look.radius.min(bar.height() * 0.5);
        let start = vec2(bar.right() - r - 48., bar.top() + 1.);
        let end = vec2(bar.right() - r, start.y);
        let accent = accent_color();
        let layer = ctx.layer(id, Order::Bar);
        let mut p = ctx.painter(layer, bar);
        p.line(start, end, 7., accent.fade(0.25 * glow * neon * shown));
        p.line(start, end, 1., accent.fade(neon * shown));
        if offset > 0.01 {
            let shift = vec2(-8. * offset, 4.);
            p.line(start + shift, end + shift, 1., css::edgerunners_selection().fade(offset * neon * shown));
        }
    }
}

#[test]
fn the_inspector_only_docks_if_the_page_keeps_its_width() {
    let gap = 10.;
    let side = 280.;
    let wide = RAIL + PAGE_MIN + side + 4. * gap;
    assert!(!fits_inspector(rect(0., 0., wide - 1., 540.), side, gap));
    assert!(fits_inspector(rect(0., 0., wide, 540.), side, gap));
}
