//! The dedicated top transport and cut-corner panels of Edgerunners.
use super::*;
use appearance::Setting;
use rust_glass::{geometry::lerp, paint::Painter};
use shell::{INSPECTOR_MAX, PAGE_MIN, RAIL, SLIDE};
use std::rc::Rc;

pub const EDGERUNNERS_SETTINGS: &[Setting] = &[
    Setting::switch("glitch", "Glitch on interaction", true),
    Setting::choice("neon", "Neon intensity", &["Low", "Medium", "High"]),
    Setting::slider("panel-glow", "Panel glow", (0., 100.), 40., "%").note("Adjusts the glow along the transport edge."),
    Setting::choice("lyrics-highlight", "Lyrics highlight", &["Cyan", "Yellow"]),
];

const NAV_TARGET: f32 = 44.;
const NAV_GAP: f32 = 6.;
const NAV_PAD: f32 = 6.;
pub const PAGE_PAD: f32 = 16.;
const GLITCH_SECONDS: f64 = 0.20;

fn fits_inspector(screen: Rect, width: f32, gap: f32) -> bool {
    screen.width() >= RAIL + PAGE_MIN + width + 4. * gap
}

pub fn cut(radius: f32) -> Corner {
    Corner::Exact { radius: vec2(radius, radius), power: 1. }
}

fn navigation_cells(area: Rect, radius: f32, field_height: f32) -> [Rect; 6] {
    let inset = radius.min(area.height() * 0.5) + NAV_PAD;
    let left = area.left() + inset;
    let right = area.right() - inset;
    let button = |x| rect(x, area.center().y - NAV_TARGET * 0.5, NAV_TARGET, NAV_TARGET);
    let back = button(left);
    let forward = button(back.right());
    let home = button(forward.right() + NAV_GAP);
    let profile = button(right - NAV_TARGET);
    let friends = button(profile.left() - NAV_GAP - NAV_TARGET);
    let search = rect(home.right() + NAV_GAP, area.center().y - field_height * 0.5,
        friends.left() - home.right() - 2. * NAV_GAP, field_height);
    [back, forward, home, search, friends, profile]
}

pub fn face(p: &mut Painter<'_>, area: Rect, radius: f32, t: css::CustomTheme) {
    let top = t.surface_bg.unwrap_or(Color::BLACK);
    let bottom = t.surface_bg_bottom.unwrap_or(top);
    let border = t.surface_border.unwrap_or(Color::TRANSPARENT);
    let opacity = t.surface_opacity.unwrap_or(1.);
    p.gradient(area, cut(radius), top.fade(opacity), bottom.fade(opacity), vec2(0., 1.));
    rim(p, area, radius, border.fade(opacity))
}

fn neon(extra: &Extras) -> f32 {
    match extra.theme_choice("neon") {
        "High" => 1.,
        "Medium" => 0.72,
        _ => 0.46,
    }
}

fn pulse(ctx: &mut Context, id: Id, enabled: bool, trigger: bool) -> f32 {
    if !enabled || ctx.theme.reduce_motion {
        ctx.set(id, None::<f64>);
        return 0.;
    }
    if trigger {
        ctx.set(id, Some(ctx.time));
    }
    let end = ctx.try_get::<Option<f64>>(id).flatten().map_or(0., |at| at + GLITCH_SECONDS);
    let left = ((end - ctx.time) / GLITCH_SECONDS).clamp(0., 1.) as f32;
    if left > 0. {
        ctx.request_repaint();
    }
    left
}

fn rim(p: &mut Painter<'_>, area: Rect, radius: f32, color: Color) {
    // Inset the stroke, including the diagonal, so it stays inside the clipped face.
    let depth = radius.min(area.width().min(area.height()) * 0.5);
    let inset = (2. - std::f32::consts::SQRT_2) * 0.5;
    p.stroke(area.shrink(0.5), cut((depth - inset).max(0.)), 1., color)
}

fn console_color() -> Color {
    let t = css::active();
    t.panel.or(t.surface_bg).unwrap_or(Color::BLACK)
}

pub fn lyrics_console(ui: &mut Ui, area: Rect, radius: f32, extra: &Extras) -> Rect {
    let color = console_color();
    let accent = accent_color();
    let mut p = ui.painter();
    let mask = p.add_mask(area, cut(radius), false, Default::default());
    p.with_mask(mask, |p| {
        p.fill(area, 0., Color { a: 1., ..color });
        let grid = accent.fade(0.035 * neon(extra));
        const GRID: f32 = 24.;
        for n in 1..(area.width() / GRID) as usize + 1 {
            let x = area.left() + n as f32 * GRID;
            p.line(vec2(x, area.top()), vec2(x, area.bottom()), 1., grid);
        }
        for n in 1..(area.height() / GRID) as usize + 1 {
            let y = area.top() + n as f32 * GRID;
            p.line(vec2(area.left(), y), vec2(area.right(), y), 1., grid);
        }
    });
    rim(&mut p, area, radius, accent.fade(0.72 * neon(extra)));
    let header = tr("Lyrics");
    let title = if header.is_ascii() {
        header.to_ascii_uppercase().chars().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")
    } else {
        header.to_owned()
    };
    let area = area.shrink(8.);
    let style = TextStyle::new(12.).mono().weight(Weight::Semibold);
    let clipped = fitted(ui, &title, &style, area.width() - 20.);
    let title = ui.layout_text(clipped.as_deref().map_or(title.as_str(), String::as_str), &style);
    ui.painter().text(area.min + vec2(8., 2.), &title, muted_color());
    let y = area.top() + 20.;
    ui.painter().line(vec2(area.left() + 4., y), vec2(area.right() - 4., y), 1., accent.fade(0.48 * neon(extra)));
    Rect { min: vec2(area.left(), y + 3.), ..area }
}

pub fn lyric_highlight(extra: &Extras) -> Color {
    let theme = css::active();
    let cyan = accent_color();
    let yellow = theme.play_bg.unwrap_or(cyan);
    let choices = if extra.theme_choice("lyrics-highlight") == "Yellow" { [yellow, cyan] } else { [cyan, yellow] };
    let bg = console_color().lerp(cyan, 0.035);
    choices.into_iter().find(|c| c.a >= 0.99 && themes::contrast(*c, bg) >= 4.5).unwrap_or_else(text_color)
}

pub fn lyrics_glitch(ctx: &mut Context, id: Id, active: Option<usize>, fresh: bool, extra: &Extras) -> f32 {
    let previous = ctx.try_get::<Option<usize>>(id).flatten();
    ctx.set(id, active);
    let changed = !fresh && previous.is_some() && active != previous;
    pulse(ctx, id.with("pulse"), !fresh && active.is_some() && extra.theme_switch("glitch"), changed)
}

pub fn lyric_signal(ui: &mut Ui, line: Rect, color: Color, split: f32, glow: f32, rtl: bool) {
    let mut p = ui.painter();
    let (x, dir) = if rtl { (line.right() - 2., -1.) } else { (line.left() + 2., 1.) };
    let (top, bottom) = (line.top() + 2., line.bottom() - 2.);
    p.line(vec2(x, top), vec2(x, bottom), 5., color.fade(0.45 * glow));
    p.line(vec2(x, top), vec2(x, bottom), 1., color);
    if split > 0. {
        let y = lerp(bottom, top, split);
        let width = (line.width() * 0.16).min(32.);
        let shift = 8. * split;
        p.line(vec2(x + dir * shift, y), vec2(x + dir * (shift + width), y), 1., accent_color().fade(split));
        p.line(vec2(x + dir * 2., y + 2.), vec2(x + dir * (2. + width), y + 2.), 1., css::edgerunners_signal().fade(split));
    }
}

pub fn lyric_afterimage(ui: &mut Ui, at: Vec2, layout: &Rc<rust_glass::text::TextLayout>, origin: Vec2, scale: f32, color: Color, glow: f32, split: f32) {
    let clip = ui.clip;
    let mut p = ui.painter();
    if glow > 0. {
        p.text_scaled(at + vec2(1., 1.), layout, color.fade(0.34 * glow), scale, origin + vec2(1., 1.));
    }
    if split > 0. {
        let y = at.y + layout.size.y * (0.2 + 0.55 * (1. - split));
        let strip = rect(clip.left(), y, clip.width(), 3.);
        let mask = p.add_mask(strip, 0., false, Default::default());
        p.with_mask(mask, |p| {
            for (shift, color) in [(5., accent_color()), (-5., css::edgerunners_signal())] {
                let delta = vec2(shift * split, 0.);
                p.text_scaled(at + delta, layout, color.fade(0.65 * split), scale, origin + delta);
            }
        });
    }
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

fn panel(ctx: &mut Context, id: &str, area: Rect, radius: f32, pad: f32, opacity: f32, colors: css::CustomTheme, draw: impl FnOnce(&mut Ui)) {
    let area = area.snap(ctx.pixels_per_point);
    let id = Id::new(("panel", Id::new(id).0));
    let layer = ctx.layer(id, Order::Bar);
    ctx.interact(id.with("block"), area, Rect::EVERYTHING, layer, Sense::Hover);
    let mut ui = Ui::new(ctx, layer, id, area.shrink(pad));
    ui.clip = area;
    ui.opacity = opacity;
    let mut p = ui.painter();
    let mask = p.add_mask(area, cut(radius), false, Default::default());
    face(&mut p, area, radius, colors);
    ui.mask = mask;
    draw(&mut ui)
}

impl Desk {
    pub fn edgerunners_layout(&mut self, ctx: &mut Context, glow: ImageId) {
        let (s, t) = (ctx.screen, self.look);
        let colors = css::active();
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
        let top = if self.v.fullscreen { s.top() } else { chrome::title_bottom(ctx) } + gap;
        let small = s.width() - 2. * gap < playback::SMALL_BAR;
        let ppp = ctx.pixels_per_point;
        let bar = rect(s.left() + gap, top, s.width() - 2. * gap, if small { 104. } else { 84. }).snap(ppp);
        let nav = rect(bar.left(), bar.bottom() + gap, bar.width(), NAV_TARGET.max(ctx.theme.control_height) + 2. * NAV_PAD).snap(ppp);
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
        let side = if dock { (bar.right() - inspector.left() + gap).max(0.) } else { 0. };
        let most = s.width() - PAGE_MIN - 3. * gap;
        let (edge, room) = self.fit_library(ctx, most, (side > 0.).then_some(side), alone || mix_full > 0.001 || self.v.expanded);
        let fold = ctx.animate_bool(Id::new("library-fold"), self.v.rail, SLIDE).clamp(0., 1.);
        let shelf = rect(bar.left(), y, lerp(self.library_width(room), RAIL, fold), bottom - y).snap(ppp);
        let mix = self.mix_place(s, shelf.right(), (y, bottom), mix_t, mix_full);
        let mut right = bar.right() - side;
        if editing && mix.docked.left() - shelf.right() - 2. * gap >= PAGE_MIN {
            right = right.min(mix.docked.left() - gap);
        }
        let page = Rect { min: vec2(shelf.right() + gap, y), max: vec2(right, bottom) }.snap(ppp);
        self.v.floating = [Rect::default(); 5];
        if editing {
            self.v.floating[4] = mix.now;
        } else if !dock && pane > 0.001 {
            self.v.floating[4] = inspector;
        }
        self.dj.anchor = dj::NOWHERE;
        if chrome > 0.001 {
            self.v.floating[0] = bar;
            let border = colors.surface_border.unwrap_or(Color::TRANSPARENT).lerp(accent_color(), 0.42 * neon(&self.extra));
            let player = css::CustomTheme { surface_border: Some(border), ..colors };
            panel(ctx, "player", bar, t.radius, 0., chrome, player, |ui| self.player_bar(ui, bar, small));
            let nav_shown = if editing { chrome } else { shown };
            self.edgerunners_navigation(ctx, nav, nav_shown);
            self.transport_edge(ctx, bar, nav, chrome);
        }
        if shown > 0.001 && !alone {
            panel(ctx, "library", shelf, t.radius, 0., shown, colors, |ui| {
                if fold > 0.5 { self.rail(ui) } else { self.shelf(ui) }
            });
            self.library_drop_target(ctx, shelf, t.radius);
            face(&mut ctx.background(), page, t.radius, colors);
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
            panel(ctx, "mix-panel", mix.now, t.radius, 0., 1. - expand, colors, |ui| self.mix_panel(ui));
        }
        if pane > 0.001 {
            let color = if self.v.last_pane == Pane::Lyrics { accent_color() } else { css::edgerunners_signal() };
            let border = colors.surface_border.unwrap_or(Color::TRANSPARENT).lerp(color, neon(&self.extra) * pane);
            let colors = css::CustomTheme { surface_border: Some(border), ..colors };
            panel(ctx, "inspector", inspector, t.radius, 16., 1., colors, |ui| self.inspector(ui));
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

    fn edgerunners_navigation(&mut self, ctx: &mut Context, area: Rect, shown: f32) {
        let radius = self.look.radius;
        let colors = css::active();
        panel(ctx, "edgerunners-navigation", area, radius, 0., shown, colors, |ui| {
            let [back, forward, home, search, friends, profile] =
                navigation_cells(ui.available(), radius, ui.ctx.theme.control_height);
            self.v.floating[1..4].copy_from_slice(&[back.union(forward), home.union(search), friends.union(profile)]);
            for (area, glyph, label, ready, go) in [
                (back, Icon::ChevronLeft, "Back", !self.v.past.is_empty(), Self::history_back as fn(&mut Self)),
                (forward, Icon::ChevronRight, "Forward", !self.v.forward.is_empty(), Self::history_forward),
            ] {
                if ready {
                    if icon(ui, label, area, glyph, tr(label), false) {
                        go(self);
                    }
                } else {
                    ui.painter().icon(area.center(), 19., glyph, muted_color().fade(0.45));
                }
            }
            if icon(ui, "Home", home, Icon::Home, tr("Home"), matches!(self.route, Route::Home(_))) {
                self.visit(Route::home());
            }
            let depth = colors.button_radius.unwrap_or_default();
            let ground = colors.button_bg.or(colors.bg_top).unwrap_or_else(ink_color);
            let ground = colors.button_hover_bg.map_or(ground, |hover| ground.lerp(hover, 0.5));
            ui.painter().fill(search, cut(depth), ground);
            ui.in_rect("search", search, |ui| {
                let hint = toolbar::search_hint(ui, search.width());
                self.search_box(ui, search.width(), hint);
            });
            self.friends_button(ui, friends);
            self.me(ui, profile.shrink(6.));
        });
    }

    fn transport_edge(&self, ctx: &mut Context, bar: Rect, nav: Rect, shown: f32) {
        let neon = neon(&self.extra);
        let glow = self.extra.theme_number("panel-glow") / 100.;
        let id = Id::new("edgerunners-transport-edge");
        let pressed = pressed_button(ctx).is_some_and(|r| bar.union(nav).contains(r.center()));
        let route = Id::new(&self.route);
        let changed = ctx.try_get::<Id>(id.with("route")).is_some_and(|old| old != route);
        ctx.set(id.with("route"), route);
        let offset = pulse(ctx, id, self.extra.theme_switch("glitch"), pressed || changed);
        let r = self.look.radius.min(bar.height() * 0.5);
        let start = vec2(bar.right() - r - 48., bar.top() + 5.);
        let end = vec2(bar.right() - r, start.y);
        let accent = accent_color();
        let layer = ctx.layer(id, Order::Bar);
        let mut p = ctx.painter(layer, bar.shrink(1.));
        p.line(start, end, 7., accent.fade(0.25 * glow * neon * shown));
        p.line(start, end, 1., accent.fade(neon * shown));
        if offset > 0.01 {
            let shift = vec2(-8. * offset, 4.);
            p.line(start + shift, end + shift, 1., css::edgerunners_signal().fade(offset * neon * shown));
            let other = vec2(shift.x * -0.5, 2.);
            p.line(start + other, end + other, 1., accent.fade(offset * neon * shown));
        }
    }
}

#[test]
fn navigation_keeps_search_and_profile_clear_of_the_chamfer() {
    let gap = css::SIZES[3].3;
    let depth = css::SIZES[0].3;
    for width in [MIN_SIZE.0, 1340.] {
        let nav = rect(gap, 140., width - 2. * gap, NAV_TARGET + 2. * NAV_PAD);
        let cells = navigation_cells(nav, depth, 36.);
        let [back, forward, home, search, _, profile] = cells;
        assert!(cells.iter().all(|c| nav.contains(c.min) && nav.contains(c.max) && c.center().y == nav.center().y));
        assert!(cells.windows(2).all(|p| p[0].right() <= p[1].left()));
        assert_eq!(back.right(), forward.left());
        assert_eq!(home.left() - forward.right(), NAV_GAP);
        assert!(search.width() >= 200.);
        assert!(profile.right() + depth.min(nav.height() * 0.5) < nav.right());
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

#[test]
fn lyrics_glitch_ends_without_another_repaint_and_respects_reduced_motion() {
    let mut ctx = Context::new();
    let extra = Extras { skin: Some(Skin::Edgerunners), ..Default::default() };
    let id = Id::new("test-lyrics");
    for (time, active, fresh, reduce, moving) in [
        (1., 0, true, false, false),
        (1.1, 1, false, false, true),
        (1.25, 1, false, false, true),
        (1.31, 1, false, false, false),
        (1.4, 2, false, true, false),
    ] {
        ctx.begin_frame(vec2(760., 540.), 1., time, &[]);
        ctx.theme.reduce_motion = reduce;
        let t = lyrics_glitch(&mut ctx, id, Some(active), fresh, &extra);
        assert_eq!(t > 0., moving);
        assert_eq!(ctx.wants_repaint(), moving);
        ctx.end_frame();
    }
}

#[test]
fn lyrics_highlight_follows_the_setting_and_preserves_contrast() {
    css::set_skin(Skin::Edgerunners);
    let mut extra = Extras { skin: Some(Skin::Edgerunners), ..Default::default() };
    assert_eq!(lyric_highlight(&extra), accent_color());
    extra.set_theme_setting("lyrics-highlight", Some("Yellow".into()));
    assert_eq!(Some(lyric_highlight(&extra)), css::active().play_bg);
    let custom = css::CustomTheme { play_bg: Some(Color::BLACK), ..Default::default() };
    css::set_active(custom);
    assert_eq!(lyric_highlight(&extra), accent_color());
    css::set_active(Default::default());
    css::set_skin(Skin::Glass);
}
