use super::*;
use chrono::{Datelike, Local, NaiveDate, TimeZone};
use std::sync::Arc;

const LIME: Color32 = Color32::from_rgb(200, 245, 106);
const LIME_DEEP: Color32 = Color32::from_rgb(180, 226, 90);
const INK: Color32 = Color32::from_rgb(21, 32, 10);
const BG: Color32 = Color32::from_rgb(17, 18, 20);
const PANEL: Color32 = Color32::from_rgb(26, 28, 32);
const RAISED: Color32 = Color32::from_rgb(35, 38, 43);
const SELECTED: Color32 = Color32::from_rgb(42, 45, 51);
const FIELD: Color32 = Color32::from_rgb(21, 23, 26);
const BAR: Color32 = Color32::from_rgb(58, 63, 71);
const TEXT: Color32 = Color32::from_rgb(243, 244, 246);
const MUTED: Color32 = Color32::from_rgb(155, 161, 172);
const VIOLET: Color32 = Color32::from_rgb(184, 172, 255);
const SKY: Color32 = Color32::from_rgb(124, 200, 255);
const CORAL: Color32 = Color32::from_rgb(255, 165, 133);
const SUN: Color32 = Color32::from_rgb(255, 211, 107);
const PINK: Color32 = Color32::from_rgb(255, 159, 207);
const LINE: Color32 = Color32::from_rgba_premultiplied(15, 15, 15, 15);
const EX: [&str; 4] = ["Просто размялся", "Отжимания", "Приседания", "Прогулка"];
const DAYS: [&str; 7] = ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Вс"];
const MONTHS: [&str; 12] = [
    "января",
    "февраля",
    "марта",
    "апреля",
    "мая",
    "июня",
    "июля",
    "августа",
    "сентября",
    "октября",
    "ноября",
    "декабря",
];
/// Regular, semibold and bold Segoe UI. Missing files fall back to egui's built-in font.
const FONTS: [&str; 3] = [
    r"C:\Windows\Fonts\segoeui.ttf",
    r"C:\Windows\Fonts\seguisb.ttf",
    r"C:\Windows\Fonts\segoeuib.ttf",
];

pub fn theme(ctx: &Context) {
    theme_with(ctx, FONTS)
}
pub fn theme_with(ctx: &Context, files: [&str; 3]) {
    let mut defs = FontDefinitions::default();
    let base = defs.families[&FontFamily::Proportional].clone();
    let names = ["regular", "semi", "bold"];
    let mut loaded = [false; 3];
    for (i, file) in files.iter().enumerate() {
        if let Ok(bytes) = std::fs::read(file) {
            defs.font_data
                .insert(names[i].into(), Arc::new(FontData::from_owned(bytes)));
            loaded[i] = true;
        }
    }
    // Prefer the requested weight, then the nearest loaded one, then egui's font for symbols.
    for (i, order) in [[0, 1, 2], [1, 2, 0], [2, 1, 0]].iter().enumerate() {
        let mut list: Vec<String> = order
            .iter()
            .filter(|&&j| loaded[j])
            .map(|&j| names[j].to_string())
            .collect();
        list.extend(base.iter().cloned());
        let family = if i == 0 {
            FontFamily::Proportional
        } else {
            FontFamily::Name(names[i].into())
        };
        defs.families.insert(family, list);
    }
    ctx.set_fonts(defs);
    ctx.set_theme(Theme::Dark);
    let mut v = Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.extreme_bg_color = FIELD;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = Color32::from_rgb(67, 89, 46);
    v.selection.stroke = Stroke::new(1.5_f32, LIME);
    for (w, stroke) in [
        (&mut v.widgets.inactive, Color32::from_white_alpha(20)),
        (&mut v.widgets.hovered, Color32::from_white_alpha(60)),
        (&mut v.widgets.active, LIME),
        (&mut v.widgets.open, LIME),
    ] {
        w.bg_fill = FIELD;
        w.weak_bg_fill = FIELD;
        w.bg_stroke = Stroke::new(1.0_f32, stroke);
        w.corner_radius = CornerRadius::same(12);
        w.fg_stroke = Stroke::new(1.0_f32, TEXT);
        w.expansion = 0.;
    }
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = vec2(10., 10.);
        s.spacing.button_padding = vec2(14., 9.);
        s.spacing.interact_size.y = 32.;
        s.text_styles.insert(TextStyle::Body, font(15., 0));
        s.text_styles.insert(TextStyle::Button, font(15., 1));
        s.text_styles.insert(TextStyle::Heading, font(30., 2));
    });
}

fn family(weight: u8) -> FontFamily {
    match weight {
        0 => FontFamily::Proportional,
        1 => FontFamily::Name("semi".into()),
        _ => FontFamily::Name("bold".into()),
    }
}
fn font(size: f32, weight: u8) -> FontId {
    FontId::new(size, family(weight))
}
fn text(s: impl Into<String>, size: f32, weight: u8, color: Color32) -> RichText {
    RichText::new(s.into())
        .size(size)
        .family(family(weight))
        .color(color)
}
fn panel(radius: u8, x: i8, y: i8) -> Frame {
    Frame::new()
        .fill(PANEL)
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(radius)
        .inner_margin(Margin::symmetric(x, y))
}
fn plural(n: usize, forms: [&str; 3]) -> String {
    let (a, b) = (n % 10, n % 100);
    let f = if a == 1 && b != 11 {
        forms[0]
    } else if (2..=4).contains(&a) && !(12..=14).contains(&b) {
        forms[1]
    } else {
        forms[2]
    };
    format!("{n} {f}")
}
fn day_title(d: NaiveDate, today: NaiveDate) -> String {
    let base = format!("{} {}", d.day(), MONTHS[d.month0() as usize]);
    let base = if d.year() == today.year() {
        base
    } else {
        format!("{base} {}", d.year())
    };
    if d == today {
        format!("Сегодня, {base}")
    } else if Some(d) == today.pred_opt() {
        format!("Вчера, {base}")
    } else {
        base
    }
}
fn day_start(d: NaiveDate) -> i64 {
    Local
        .from_local_datetime(&d.and_hms_opt(0, 0, 0).unwrap_or_default())
        .earliest()
        .map_or(0, |x| x.timestamp_millis())
}
fn color_of(e: &Entry) -> Color32 {
    if e.skipped {
        return CORAL;
    }
    match e.name.as_str() {
        "Отжимания" => VIOLET,
        "Приседания" => SKY,
        "Просто размялся" | "Прогулка" => LIME,
        n => [SUN, PINK, SKY, VIOLET][n.chars().map(|c| c as usize).sum::<usize>() % 4],
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Icon {
    None,
    Play,
    Pause,
    Check,
    Clock,
}
fn paint_icon(p: &Painter, icon: Icon, c: Pos2, color: Color32) {
    let s = Stroke::new(2.4_f32, color);
    match icon {
        Icon::None => {}
        Icon::Play => {
            p.add(Shape::convex_polygon(
                vec![c + vec2(-4., -6.), c + vec2(7., 0.), c + vec2(-4., 6.)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Pause => {
            for x in [-3.5, 3.5] {
                p.rect_filled(
                    Rect::from_center_size(c + vec2(x, 0.), vec2(3., 13.)),
                    1,
                    color,
                );
            }
        }
        Icon::Check => {
            p.line(
                vec![c + vec2(-6., 0.), c + vec2(-2., 5.), c + vec2(7., -5.)],
                s,
            );
        }
        Icon::Clock => {
            p.circle_stroke(c, 7., Stroke::new(1.8_f32, color));
            p.line(
                vec![c + vec2(0., -4.), c, c + vec2(3., 2.)],
                Stroke::new(1.8_f32, color),
            );
        }
    }
}

/// A painted button: `width` 0 sizes it to the label, `f32::INFINITY` fills the row.
#[allow(clippy::too_many_arguments)]
fn button(
    ui: &mut Ui,
    label: &str,
    icon: Icon,
    fill: Color32,
    fg: Color32,
    stroke: Stroke,
    height: f32,
    width: f32,
    size: f32,
    radius: u8,
) -> Response {
    let galley = ui.painter().layout_no_wrap(label.into(), font(size, 2), fg);
    let icon_w = if icon == Icon::None { 0. } else { 22. };
    let natural = galley.size().x + icon_w + 2. * (size + 4.);
    let w = if width.is_infinite() {
        ui.available_width()
    } else {
        natural.max(width)
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if resp.hovered() && fill.a() > 0 {
            fill.lerp_to_gamma(Color32::WHITE, 0.08)
        } else {
            fill
        };
        let p = ui.painter();
        p.rect(rect, radius, fill, stroke, StrokeKind::Inside);
        let start = rect.center().x - (galley.size().x + icon_w) / 2.;
        let fg = if resp.hovered() && fill.a() == 0 {
            TEXT
        } else {
            fg
        };
        paint_icon(p, icon, pos2(start + 8., rect.center().y), fg);
        p.galley_with_override_text_color(
            pos2(start + icon_w, rect.center().y - galley.size().y / 2.),
            galley,
            fg,
        );
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}
fn primary(ui: &mut Ui, label: &str, icon: Icon, width: f32, height: f32) -> Response {
    button(
        ui,
        label,
        icon,
        LIME,
        INK,
        Stroke::NONE,
        height,
        width,
        15.,
        14,
    )
}
fn secondary(ui: &mut Ui, label: &str, icon: Icon, width: f32, height: f32) -> Response {
    button(
        ui,
        label,
        icon,
        RAISED,
        TEXT,
        Stroke::NONE,
        height,
        width,
        15.,
        14,
    )
}
fn ghost(ui: &mut Ui, label: &str, width: f32, height: f32) -> Response {
    button(
        ui,
        label,
        Icon::None,
        Color32::TRANSPARENT,
        MUTED,
        Stroke::NONE,
        height,
        width,
        14.,
        14,
    )
}
fn field_label(ui: &mut Ui, label: &str) {
    ui.label(text(label, 13., 1, MUTED));
}
fn text_field(ui: &mut Ui, value: &mut String, width: f32, limit: usize, hint: &str) -> Response {
    ui.add(
        TextEdit::singleline(value)
            .font(font(15., 0))
            .margin(Margin::symmetric(14, 14))
            .min_size(vec2(width, 48.))
            .desired_width(width)
            .char_limit(limit)
            .hint_text(text(hint, 15., 0, Color32::from_rgb(125, 131, 142))),
    )
}
fn number_field(
    ui: &mut Ui,
    value: &mut i64,
    range: std::ops::RangeInclusive<i64>,
    unit: &str,
    width: f32,
) {
    ui.scope(|ui| {
        ui.style_mut().override_font_id = Some(font(17., 1));
        ui.add_sized(
            [width, 48.],
            DragValue::new(value)
                .range(range)
                .suffix(format!(" {unit}")),
        );
    });
}
fn switch(ui: &mut Ui, on: &mut bool, title: &str, sub: &str) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 58.), Sense::click());
    if resp.clicked() {
        *on = !*on
    }
    let p = ui.painter();
    p.text(
        rect.left_center() + vec2(0., -9.),
        Align2::LEFT_CENTER,
        title,
        font(15., 1),
        TEXT,
    );
    p.text(
        rect.left_center() + vec2(0., 11.),
        Align2::LEFT_CENTER,
        sub,
        font(13., 0),
        MUTED,
    );
    let track = Rect::from_min_size(rect.right_center() - vec2(48., 14.), vec2(48., 28.));
    let k = ui.ctx().animate_bool(resp.id, *on);
    p.rect_filled(track, 14, BAR.lerp_to_gamma(LIME, k));
    p.circle_filled(
        pos2(track.left() + 14. + 20. * k, track.center().y),
        11.,
        Color32::from_rgb(199, 203, 210).lerp_to_gamma(INK, k),
    );
    resp.on_hover_cursor(CursorIcon::PointingHand);
}
fn logo(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(26., 22.), Sense::hover());
    for (i, a) in [(0., 255), (11., 140)] {
        let x = r.left() + 4. + i;
        let c = Color32::from_rgba_unmultiplied(200, 245, 106, a);
        ui.painter().add(Shape::convex_polygon(
            vec![
                pos2(x + 8., r.top() + 1.),
                pos2(x + 15., r.top() + 1.),
                pos2(x + 7., r.bottom() - 1.),
                pos2(x, r.bottom() - 1.),
            ],
            c,
            Stroke::NONE,
        ));
    }
    ui.label(text("MoveTime", 20., 2, TEXT));
}

/// Fill a simple polygon of any shape by ear clipping; egui fills only convex ones.
fn fill_polygon(out: &mut Vec<Shape>, pts: &[Pos2], color: Color32) {
    let mut idx: Vec<usize> = (0..pts.len()).collect();
    let area: f32 = (0..pts.len())
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    if area < 0. {
        idx.reverse()
    }
    let mut mesh = Mesh::default();
    for &q in pts {
        mesh.colored_vertex(q, color);
    }
    let cross = |a: Pos2, b: Pos2, c: Pos2| (b - a).x * (c - a).y - (b - a).y * (c - a).x;
    let mut guard = 0;
    while idx.len() > 3 && guard < 10_000 {
        guard += 1;
        let n = idx.len();
        let mut clipped = false;
        for i in 0..n {
            let (a, b, c) = (idx[(i + n - 1) % n], idx[i], idx[(i + 1) % n]);
            if cross(pts[a], pts[b], pts[c]) <= 0. {
                continue;
            }
            let inside = idx.iter().any(|&j| {
                j != a
                    && j != b
                    && j != c
                    && cross(pts[a], pts[b], pts[j]) > 0.
                    && cross(pts[b], pts[c], pts[j]) > 0.
                    && cross(pts[c], pts[a], pts[j]) > 0.
            });
            if !inside {
                mesh.add_triangle(a as u32, b as u32, c as u32);
                idx.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        mesh.add_triangle(idx[0] as u32, idx[1] as u32, idx[2] as u32);
    }
    out.push(Shape::mesh(mesh));
}
/// Thick polyline with round caps and joins.
fn stroke_path(out: &mut Vec<Shape>, pts: &[Pos2], width: f32, color: Color32) {
    out.push(Shape::line(pts.to_vec(), Stroke::new(width, color)));
    for &q in pts {
        out.push(Shape::circle_filled(q, width / 2., color));
    }
}

/// The original MoveTime athlete, drawn from its 330×240 SVG source.
fn athlete(rect: Rect) -> Vec<Shape> {
    let mut out = Vec::new();
    let p = &mut out;
    let s = rect.height() / 240.;
    let o = rect.min;
    let pt = |x: f32, y: f32| o + vec2(x, y) * s;
    let quad = |a: (f32, f32), c: (f32, f32), b: (f32, f32), out: &mut Vec<Pos2>| {
        for i in 1..=14 {
            let t = i as f32 / 14.;
            let u = 1. - t;
            out.push(pt(
                u * u * a.0 + 2. * u * t * c.0 + t * t * b.0,
                u * u * a.1 + 2. * u * t * c.1 + t * t * b.1,
            ));
        }
    };
    let outline = |p: &mut Vec<Shape>, pts: &[Pos2], fill: Color32| {
        fill_polygon(p, pts, fill);
        let mut closed = pts.to_vec();
        closed.push(pts[0]);
        stroke_path(p, &closed, 3. * s, INK);
    };
    p.push(Shape::circle_filled(pt(166., 120.), 115. * s, LIME_DEEP));
    let thin = 3. * s;
    stroke_path(p, &[pt(54., 218.), pt(293., 218.)], thin, INK);
    for seg in [
        [(73., 74.), (59., 65.)],
        [(80., 65.), (75., 50.)],
        [(243., 83.), (261., 73.)],
        [(248., 93.), (271., 91.)],
    ] {
        stroke_path(
            p,
            &[pt(seg[0].0, seg[0].1), pt(seg[1].0, seg[1].1)],
            thin,
            INK,
        );
    }
    stroke_path(
        p,
        &[
            pt(100., 212.),
            pt(148., 126.),
            pt(181., 139.),
            pt(226., 212.),
        ],
        24. * s,
        INK,
    );
    stroke_path(p, &[pt(140., 142.), pt(180., 141.)], 25. * s, INK);
    let mut shoe = vec![pt(90., 204.), pt(108., 211.), pt(105., 218.), pt(66., 218.)];
    quad((66., 218.), (66., 208.), (90., 204.), &mut shoe);
    shoe.pop();
    outline(p, &shoe, Color32::WHITE);
    let mut shoe = vec![pt(216., 210.), pt(233., 203.)];
    quad((233., 203.), (258., 208.), (256., 218.), &mut shoe);
    shoe.push(pt(216., 218.));
    outline(p, &shoe, Color32::WHITE);
    let mut arm = vec![pt(140., 97.)];
    quad((140., 97.), (123., 79.), (95., 93.), &mut arm);
    arm.push(pt(54., 120.));
    stroke_path(p, &arm, 15. * s, INK);
    let mut arm = vec![pt(170., 87.)];
    quad((170., 87.), (151., 38.), (96., 32.), &mut arm);
    stroke_path(p, &arm, 15. * s, INK);
    let mut torso = vec![pt(139., 78.)];
    quad((139., 78.), (164., 65.), (177., 88.), &mut torso);
    torso.push(pt(194., 137.));
    quad((194., 137.), (161., 128.), (132., 140.), &mut torso);
    torso.extend([pt(138., 112.), pt(118., 95.)]);
    outline(p, &torso, Color32::from_rgb(160, 147, 255));
    stroke_path(
        p,
        &[pt(144., 95.), pt(154., 112.), pt(166., 92.)],
        5. * s,
        Color32::WHITE,
    );
    let mut face = vec![pt(131., 79.)];
    quad((131., 79.), (109., 77.), (107., 55.), &mut face);
    face.extend([pt(129., 49.), pt(140., 70.)]);
    outline(p, &face, Color32::WHITE);
    let mut hair = vec![pt(111., 65.)];
    quad((111., 65.), (91., 59.), (107., 49.), &mut hair);
    quad((107., 49.), (125., 33.), (137., 50.), &mut hair);
    hair.extend([pt(133., 66.), pt(122., 56.)]);
    outline(p, &hair, INK);
    stroke_path(p, &[pt(95., 32.), pt(78., 34.)], 10. * s, INK);
    stroke_path(p, &[pt(55., 120.), pt(46., 130.)], 10. * s, INK);
    out
}

fn ring(p: &Painter, c: Pos2, r: f32, width: f32, f: f32) {
    p.circle_stroke(c, r, Stroke::new(width, SELECTED));
    if f <= 0. {
        return;
    }
    let n = (64. * f).ceil().max(2.) as usize;
    let pts: Vec<Pos2> = (0..=n)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * f * i as f32 / n as f32;
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    p.add(Shape::line(pts.clone(), Stroke::new(width, LIME)));
    for q in [pts[0], pts[n]] {
        p.circle_filled(q, width / 2., LIME);
    }
}

fn stats(rows: &[Entry], start: i64) -> [usize; 3] {
    let mut a = [0; 3];
    for r in rows.iter().take_while(|r| r.time >= start) {
        if r.skipped {
            a[2] += 1
        } else {
            a[0] += 1;
            if r.name == EX[1] {
                a[1] += r.reps as usize
            }
        }
    }
    a
}
/// Workouts per day from Monday of the current week, and today's index.
fn week(rows: &[Entry], t: i64) -> ([usize; 7], usize) {
    let today = local(t).date_naive();
    let index = today.weekday().num_days_from_monday() as usize;
    let monday = today - chrono::Days::new(index as u64);
    let mut week = [0usize; 7];
    for e in rows {
        let d = (local(e.time).date_naive() - monday).num_days();
        if d < 0 {
            break;
        }
        if d < 7 && !e.skipped {
            week[d as usize] += 1
        }
    }
    (week, index)
}
fn row(ui: &mut Ui, e: &Entry) {
    let bg = ui.painter().add(Shape::Noop);
    let resp = Frame::new()
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.;
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !e.skipped {
                        ui.label(text(duration(e.seconds), 14., 0, MUTED));
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add_sized(
                            [44., 34.],
                            Label::new(text(
                                local(e.time).format("%H:%M").to_string(),
                                14.,
                                0,
                                MUTED,
                            )),
                        );
                        let color = color_of(e);
                        let (r, _) = ui.allocate_exact_size(vec2(34., 34.), Sense::hover());
                        ui.painter().rect_filled(r, 10, color.gamma_multiply(0.14));
                        let mark: String = if e.skipped {
                            "—".into()
                        } else {
                            e.name.chars().take(2).collect()
                        };
                        ui.painter().text(
                            r.center(),
                            Align2::CENTER_CENTER,
                            mark,
                            font(13., 2),
                            color,
                        );
                        if e.skipped {
                            ui.label(text("Пропуск", 15., 2, CORAL));
                        } else {
                            ui.add(Label::new(text(&e.name, 15., 2, TEXT)).truncate());
                        }
                        if e.reps > 0 {
                            Frame::new()
                                .fill(RAISED)
                                .corner_radius(8)
                                .inner_margin(Margin::symmetric(8, 2))
                                .show(ui, |ui| {
                                    ui.label(text(format!("× {}", e.reps), 13., 2, TEXT))
                                });
                        }
                        if !e.note.is_empty() {
                            ui.add(Label::new(text(&e.note, 13., 0, MUTED)).truncate());
                        }
                    });
                });
            });
        })
        .response;
    if resp.hovered() {
        ui.painter().set(
            bg,
            Shape::rect_filled(resp.rect, 14, Color32::from_rgb(31, 34, 39)),
        );
    }
}
fn empty(ui: &mut Ui) {
    Frame::new()
        .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(30)))
        .corner_radius(20)
        .inner_margin(24)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.label(text("Здесь появятся разминки и пропуски.", 14., 0, MUTED))
            });
        });
}
fn list(ui: &mut Ui, rows: &[&Entry]) {
    panel(20, 6, 6).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 0.;
        for e in rows {
            row(ui, e)
        }
    });
}

impl App {
    pub fn draw(&mut self, ctx: &Context, t: i64) {
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(28, 22)),
            )
            .show(ctx, |ui| {
                if self.error {
                    Frame::new()
                        .fill(Color32::from_rgb(152, 39, 50))
                        .corner_radius(12)
                        .inner_margin(Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(text(
                                "Ошибка записи MoveTime.json. Проверь права доступа.",
                                14.,
                                1,
                                TEXT,
                            ));
                        });
                }
                if self.rest.is_some() {
                    self.exercise(ui, t);
                    return;
                }
                self.header(ui);
                ui.add_space(14.);
                ScrollArea::vertical()
                    .id_salt((self.page, self.history_page))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        match self.page {
                            0 => self.home(ui, t),
                            1 => self.history(ui, t),
                            2 => self.settings(ui),
                            _ => self.account(ui),
                        }
                        ui.add_space(8.);
                    });
            });
    }
    fn header(&mut self, ui: &mut Ui) {
        let cloud = if self.cloud.owner.is_some() {
            if self.pending() > 0 {
                "В очереди"
            } else {
                "В облаке"
            }
        } else {
            "Облако"
        };
        let mut nav = |ui: &mut Ui| {
            // Inside a right-to-left row the tabs are added from the end to keep their order.
            let rtl = ui.layout().prefer_right_to_left();
            panel(14, 4, 4).show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 2.;
                ui.horizontal(|ui| {
                    let mut tabs: Vec<(usize, &str)> = ["Сегодня", "История", "Настройки", cloud]
                        .into_iter()
                        .enumerate()
                        .collect();
                    if rtl {
                        tabs.reverse()
                    }
                    for (i, label) in tabs {
                        let sel = self.page == i;
                        let (fill, fg) = if sel {
                            (SELECTED, TEXT)
                        } else {
                            (Color32::TRANSPARENT, MUTED)
                        };
                        if button(
                            ui,
                            label,
                            Icon::None,
                            fill,
                            fg,
                            Stroke::NONE,
                            36.,
                            0.,
                            14.,
                            10,
                        )
                        .clicked()
                        {
                            self.page = i
                        }
                    }
                });
            });
        };
        if ui.available_width() > 640. {
            ui.horizontal(|ui| {
                logo(ui);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| nav(ui));
            });
        } else {
            ui.horizontal(logo);
            ui.add_space(4.);
            nav(ui);
        }
    }
    fn home(&mut self, ui: &mut Ui, t: i64) {
        let open = self
            .state
            .cfg
            .allowed(&local(t).format("%H:%M").to_string());
        let paused = self.state.paused > 0;
        let total = self.state.cfg.interval * 60000;
        let left = if paused {
            self.state.paused
        } else {
            (self.state.due - t).max(0)
        };
        let wide = ui.available_width() > 600.;
        let frame = Frame::new()
            .fill(LIME)
            .corner_radius(28)
            .inner_margin(if wide {
                Margin::symmetric(34, 28)
            } else {
                Margin::same(22)
            })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let art = ui.painter().add(Shape::Noop);
                ui.spacing_mut().item_spacing.y = 4.;
                let caption = if paused {
                    "Таймер на паузе".to_string()
                } else if open {
                    "До разминки".into()
                } else {
                    format!("Тихие часы до {}", self.state.cfg.from)
                };
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(8., 8.), Sense::hover());
                    ui.painter().circle_filled(r.center(), 4., INK);
                    ui.label(text(caption, 14., 2, INK));
                });
                let clock = if !open && !paused {
                    "—:—".into()
                } else {
                    duration((left + 999) / 1000)
                };
                ui.label(text(clock, if wide { 88. } else { 64. }, 2, INK));
                let progress = |ui: &mut Ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(160., 6.), Sense::hover());
                    ui.painter().rect_filled(r, 3, INK.gamma_multiply(0.15));
                    let f = if !open && !paused {
                        0.
                    } else {
                        (1. - left as f32 / total as f32).clamp(0., 1.)
                    };
                    ui.painter().rect_filled(
                        Rect::from_min_size(r.min, vec2(r.width() * f, 6.)),
                        3,
                        INK,
                    );
                    let passed = ((total - left).max(0) / 60000).min(self.state.cfg.interval);
                    let sub = if !open && !paused {
                        format!(
                            "напоминания с {} до {}",
                            self.state.cfg.from, self.state.cfg.until
                        )
                    } else if paused {
                        format!("осталось {} мин", (left + 59999) / 60000)
                    } else {
                        format!(
                            "{passed} из {} мин · следующая в {}",
                            self.state.cfg.interval,
                            local(self.state.due).format("%H:%M")
                        )
                    };
                    ui.label(text(sub, 13., 1, Color32::from_rgb(43, 58, 24)));
                };
                if wide {
                    ui.horizontal(progress);
                } else {
                    progress(ui);
                }
                ui.add_space(14.);
                ui.horizontal_wrapped(|ui| {
                    if button(
                        ui,
                        "Размяться сейчас",
                        Icon::Play,
                        INK,
                        Color32::WHITE,
                        Stroke::NONE,
                        48.,
                        0.,
                        15.,
                        14,
                    )
                    .clicked()
                    {
                        self.begin(false)
                    }
                    let (label, icon) = if paused {
                        ("Продолжить", Icon::Play)
                    } else {
                        ("Пауза", Icon::Pause)
                    };
                    if button(
                        ui,
                        label,
                        icon,
                        Color32::from_white_alpha(70),
                        INK,
                        Stroke::new(1.5_f32, INK.gamma_multiply(0.25)),
                        48.,
                        0.,
                        15.,
                        14,
                    )
                    .clicked()
                    {
                        self.state.pause(t);
                        self.save_state()
                    }
                });
                art
            });
        // The athlete sits behind the text on the right; on narrow windows it is left out.
        let rect = frame.response.rect;
        if rect.width() > 640. {
            let h = rect.height();
            let w = h * 330. / 240.;
            let art = Rect::from_min_size(
                pos2(rect.right() - w - rect.width() * 0.02, rect.top()),
                vec2(w, h),
            );
            ui.painter().set(frame.inner, Shape::Vec(athlete(art)));
        }
        ui.add_space(4.);

        let today = local(t).date_naive();
        let rows = self.entries();
        let end = rows.partition_point(|e| local(e.time).date_naive() == today);
        let [done, push, miss] = stats(&rows[..end], 0);
        let (days, now_index) = week(rows, t);
        let n = if ui.available_width() > 600. { 4 } else { 2 };
        let cards: [(&str, String, Color32, &str); 3] = [
            ("Разминки", done.to_string(), LIME, "сегодня"),
            ("Отжимания", push.to_string(), VIOLET, "повторений"),
            ("Пропуски", miss.to_string(), CORAL, "сегодня"),
        ];
        let mut items: Vec<Option<usize>> = (0..3).map(Some).collect();
        items.push(None);
        for chunk in items.chunks(n) {
            ui.columns(n, |cols| {
                for (col, item) in cols.iter_mut().zip(chunk) {
                    panel(20, 18, 16).show(col, |ui| {
                        ui.set_width(ui.available_width());
                        ui.set_min_height(84.);
                        ui.spacing_mut().item_spacing.y = 4.;
                        match item {
                            Some(i) => {
                                let (name, value, color, sub) = &cards[*i];
                                ui.label(text(*name, 13., 1, MUTED));
                                ui.label(text(value, 30., 2, *color));
                                ui.label(text(*sub, 12., 0, MUTED));
                            }
                            None => {
                                ui.label(text("Неделя", 13., 1, MUTED));
                                let (r, _) = ui.allocate_exact_size(
                                    vec2(ui.available_width(), 40.),
                                    Sense::hover(),
                                );
                                let max = *days.iter().max().unwrap_or(&0).max(&1) as f32;
                                let gap = 5.;
                                let bw = (r.width() - gap * 6.) / 7.;
                                for (i, &c) in days.iter().enumerate() {
                                    let h = if i > now_index {
                                        3.
                                    } else {
                                        (c as f32 / max * r.height()).max(4.)
                                    };
                                    let x = r.left() + i as f32 * (bw + gap);
                                    let color = if i == now_index {
                                        LIME
                                    } else if i > now_index {
                                        SELECTED
                                    } else {
                                        BAR
                                    };
                                    ui.painter().rect_filled(
                                        Rect::from_min_max(
                                            pos2(x, r.bottom() - h),
                                            pos2(x + bw, r.bottom()),
                                        ),
                                        4,
                                        color,
                                    );
                                    ui.painter().text(
                                        pos2(x + bw / 2., r.bottom() + 10.),
                                        Align2::CENTER_CENTER,
                                        DAYS[i],
                                        font(10., 0),
                                        MUTED,
                                    );
                                }
                                ui.add_space(14.);
                            }
                        }
                    });
                }
            });
        }
        ui.add_space(14.);
        let mut all = false;
        ui.horizontal(|ui| {
            ui.label(text("Сегодня", 19., 2, TEXT));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(
                    ui,
                    "Вся история  →",
                    Icon::None,
                    Color32::TRANSPARENT,
                    LIME,
                    Stroke::NONE,
                    32.,
                    0.,
                    14.,
                    10,
                )
                .clicked()
                {
                    all = true
                }
            });
        });
        let recent: Vec<&Entry> = rows[..end.min(5)].iter().collect();
        if recent.is_empty() {
            empty(ui)
        } else {
            list(ui, &recent)
        }
        if all {
            self.page = 1
        }
    }
    fn history(&mut self, ui: &mut Ui, t: i64) {
        let rows = self.entries();
        let [count, push, miss] = stats(rows, t - 7 * 86400000);
        let summary = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing.x = 18.;
            for (n, label, color) in [
                (
                    count,
                    plural(count, ["разминка", "разминки", "разминок"]),
                    LIME,
                ),
                (
                    push,
                    plural(push, ["отжимание", "отжимания", "отжиманий"]),
                    VIOLET,
                ),
                (
                    miss,
                    plural(miss, ["пропуск", "пропуска", "пропусков"]),
                    CORAL,
                ),
            ] {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.;
                    ui.label(text(n.to_string(), 18., 2, color));
                    ui.label(text(
                        label.split_once(' ').map_or("", |x| x.1),
                        14.,
                        0,
                        MUTED,
                    ));
                });
            }
        };
        if ui.available_width() > 640. {
            ui.horizontal(|ui| {
                ui.label(text("История", 30., 2, TEXT));
                ui.with_layout(Layout::right_to_left(Align::Max), |ui| {
                    ui.add_space(0.);
                    ui.with_layout(Layout::left_to_right(Align::Center), summary);
                });
            });
        } else {
            ui.label(text("История", 30., 2, TEXT));
            ui.horizontal_wrapped(summary);
        }
        ui.label(text("за последние 7 дней", 12., 0, MUTED));
        ui.add_space(6.);

        let (days, now_index) = week(rows, t);
        panel(22, 22, 18).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(text("Эта неделя", 15., 2, TEXT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(text("разминок в день", 13., 0, MUTED))
                });
            });
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 150.), Sense::hover());
            let chart = Rect::from_min_max(r.min + vec2(0., 8.), pos2(r.right(), r.bottom() - 26.));
            let p = ui.painter();
            p.line_segment(
                [chart.left_bottom(), chart.right_bottom()],
                Stroke::new(1.0_f32, Color32::from_white_alpha(20)),
            );
            let max = *days.iter().max().unwrap_or(&0).max(&1) as f32;
            let gap = 14.;
            let col = (chart.width() - gap * 6.) / 7.;
            for (i, &c) in days.iter().enumerate() {
                let cx = chart.left() + col / 2. + i as f32 * (col + gap);
                let bw = col.min(54.);
                let future = i > now_index;
                let h = if future {
                    4.
                } else {
                    (c as f32 / max * (chart.height() - 22.)).max(4.)
                };
                let color = if i == now_index {
                    LIME
                } else if future {
                    SELECTED
                } else {
                    BAR
                };
                let bar = Rect::from_min_max(
                    pos2(cx - bw / 2., chart.bottom() - h),
                    pos2(cx + bw / 2., chart.bottom()),
                );
                p.rect_filled(
                    bar,
                    CornerRadius {
                        nw: 8,
                        ne: 8,
                        sw: 3,
                        se: 3,
                    },
                    color,
                );
                if !future {
                    p.text(
                        pos2(cx, bar.top() - 10.),
                        Align2::CENTER_CENTER,
                        c.to_string(),
                        font(12., 2),
                        if i == now_index { LIME } else { MUTED },
                    );
                }
                p.text(
                    pos2(cx, r.bottom() - 9.),
                    Align2::CENTER_CENTER,
                    DAYS[i],
                    font(12., 1),
                    if i == now_index { TEXT } else { MUTED },
                );
            }
        });

        // Bound egui layout and text cache costs even for years of history.
        let pages = rows.len().div_ceil(50).max(1);
        let index = self.history_page.min(pages - 1);
        let mut next = index;
        if pages > 1 {
            ui.add_space(6.);
            ui.horizontal(|ui| {
                if secondary(ui, "Новее", Icon::None, 0., 38.).clicked() {
                    next = index.saturating_sub(1)
                }
                ui.label(text(format!("{} / {}", index + 1, pages), 14., 1, MUTED));
                if secondary(ui, "Старее", Icon::None, 0., 38.).clicked() {
                    next = (index + 1).min(pages - 1)
                }
            });
        }
        let page = &rows[index * 50..rows.len().min(index * 50 + 50)];
        if page.is_empty() {
            ui.add_space(10.);
            empty(ui);
        }
        let today = local(t).date_naive();
        let mut i = 0;
        while i < page.len() {
            let date = local(page[i].time).date_naive();
            let mut j = i;
            while j < page.len() && local(page[j].time).date_naive() == date {
                j += 1
            }
            // Count the whole day, even when it continues on the next page.
            let (start, end) = (day_start(date), day_start(date + chrono::Days::new(1)));
            let all = &rows[rows.partition_point(|e| e.time >= end)
                ..rows.partition_point(|e| e.time >= start)];
            let done: Vec<&Entry> = all.iter().filter(|e| !e.skipped).collect();
            let secs: i64 = done.iter().map(|e| e.seconds).sum();
            ui.add_space(14.);
            ui.horizontal(|ui| {
                ui.add_space(6.);
                ui.label(text(day_title(date, today), 13., 2, MUTED));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(6.);
                    ui.label(text(
                        format!(
                            "{} · {}",
                            plural(done.len(), ["разминка", "разминки", "разминок"]),
                            duration(secs)
                        ),
                        13.,
                        2,
                        MUTED,
                    ));
                });
            });
            list(ui, &page[i..j].iter().collect::<Vec<_>>());
            i = j;
        }
        self.history_page = next;
    }
    fn settings(&mut self, ui: &mut Ui) {
        ui.label(text("Настройки", 30., 2, TEXT));
        ui.add_space(8.);
        let two = ui.available_width() > 640.;
        let c = &mut self.draft;
        let rhythm = |ui: &mut Ui, c: &mut Config| {
            ui.label(text("Ритм", 15., 2, TEXT));
            let w = (ui.available_width() - 20.) / 3.;
            ui.horizontal(|ui| {
                for (label, val, range, unit) in [
                    ("Интервал", &mut c.interval, 1..=720, "мин"),
                    ("Отложить", &mut c.delay, 1..=120, "мин"),
                    ("Цель", &mut c.target, 5..=3600, "сек"),
                ] {
                    ui.vertical(|ui| {
                        ui.set_width(w);
                        field_label(ui, label);
                        number_field(ui, val, range, unit, w);
                    });
                }
            });
            ui.label(text(
                "Цель задаёт длину обратного отсчёта. Закончить можно в любой момент.",
                13.,
                0,
                MUTED,
            ));
        };
        let hours = |ui: &mut Ui, c: &mut Config| {
            ui.label(text("Часы активности", 15., 2, TEXT));
            let w = (ui.available_width() - 34.) / 2.;
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(w);
                    field_label(ui, "Напоминать с");
                    text_field(ui, &mut c.from, w, 5, "09:00");
                });
                ui.vertical(|ui| {
                    ui.add_space(24.);
                    ui.add_sized([14., 48.], Label::new(text("→", 15., 0, MUTED)));
                });
                ui.vertical(|ui| {
                    ui.set_width(w);
                    field_label(ui, "До");
                    text_field(ui, &mut c.until, w, 5, "20:00");
                });
            });
            ui.label(text(
                "Формат ЧЧ:ММ. Одинаковое время — круглосуточно, можно через полночь.",
                13.,
                0,
                MUTED,
            ));
        };
        let toggles = |ui: &mut Ui, c: &mut Config| {
            switch(
                ui,
                &mut c.big,
                "Разворачивать на весь экран",
                "Окно встанет поверх остальных",
            );
            let y = ui.cursor().top() - 5.;
            ui.painter().hline(
                ui.max_rect().x_range(),
                y,
                Stroke::new(1.0_f32, Color32::from_white_alpha(16)),
            );
            switch(
                ui,
                &mut c.sound,
                "Системный звук",
                "Короткий сигнал при напоминании",
            );
        };
        let custom = |ui: &mut Ui, c: &mut Config| {
            ui.label(text("Свои упражнения", 15., 2, TEXT));
            let names: Vec<String> = c
                .custom
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            let mut remove = None;
            if !names.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8., 8.);
                    for (i, name) in names.iter().enumerate() {
                        Frame::new()
                            .fill(RAISED)
                            .corner_radius(10)
                            .inner_margin(Margin {
                                left: 12,
                                right: 4,
                                top: 4,
                                bottom: 4,
                            })
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.x = 4.;
                                ui.horizontal(|ui| {
                                    ui.label(text(name, 14., 2, TEXT));
                                    let x = button(
                                        ui,
                                        "×",
                                        Icon::None,
                                        Color32::TRANSPARENT,
                                        MUTED,
                                        Stroke::NONE,
                                        28.,
                                        28.,
                                        16.,
                                        8,
                                    );
                                    if x.on_hover_text("Убрать").clicked() {
                                        remove = Some(i)
                                    }
                                });
                            });
                    }
                });
            }
            if let Some(i) = remove {
                c.custom = names
                    .iter()
                    .enumerate()
                    .filter(|&(j, _)| j != i)
                    .map(|(_, n)| n.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
            }
            let id = ui.id().with("new-exercise");
            let mut draft: String = ui.data_mut(|d| d.get_temp(id).unwrap_or_default());
            let w = ui.available_width();
            let resp = text_field(ui, &mut draft, w, 40, "Добавить, например Растяжка");
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            let name = draft.replace(',', " ").trim().to_string();
            if enter
                && !name.is_empty()
                && !names.contains(&name)
                && c.custom.len() + name.len() + 2 <= 180
            {
                c.custom = if c.custom.trim().is_empty() {
                    name
                } else {
                    format!("{}, {name}", c.custom.trim().trim_end_matches(','))
                };
                draft.clear();
                resp.request_focus();
            }
            ui.data_mut(|d| d.insert_temp(id, draft));
            ui.label(text(
                "Enter — добавить. Появятся кнопками в окне разминки.",
                13.,
                0,
                MUTED,
            ));
        };
        let card = |ui: &mut Ui, h: f32, c: &mut Config, f: &dyn Fn(&mut Ui, &mut Config)| {
            panel(22, 22, 20).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(h);
                f(ui, c)
            });
        };
        if two {
            for (h, a, b) in [
                (
                    150.,
                    &rhythm as &dyn Fn(&mut Ui, &mut Config),
                    &hours as &dyn Fn(&mut Ui, &mut Config),
                ),
                (170., &toggles, &custom),
            ] {
                ui.columns(2, |cols| {
                    card(&mut cols[0], h, c, a);
                    card(&mut cols[1], h, c, b);
                });
                ui.add_space(4.);
            }
        } else {
            for f in [
                &rhythm as &dyn Fn(&mut Ui, &mut Config),
                &hours,
                &toggles,
                &custom,
            ] {
                card(ui, 0., c, f);
                ui.add_space(4.);
            }
        }
        let valid = c.valid();
        let mut save = false;
        panel(18, 12, 12).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.add_space(8.);
                let (msg, color) = if valid {
                    ("После сохранения таймер начнётся заново.", MUTED)
                } else {
                    ("Проверь время и интервалы.", CORAL)
                };
                ui.label(text(msg, 13., if valid { 0 } else { 2 }, color));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if valid {
                        save = primary(ui, "Сохранить", Icon::None, 0., 46.).clicked();
                    } else {
                        button(
                            ui,
                            "Сохранить",
                            Icon::None,
                            RAISED,
                            MUTED,
                            Stroke::NONE,
                            46.,
                            0.,
                            15.,
                            14,
                        );
                    }
                });
            });
        });
        if save {
            self.state.cfg = c.clone();
            self.state.schedule(now(), c.interval);
            self.save_state();
            self.page = 0;
        }
    }
    fn pending(&self) -> usize {
        self.cloud
            .owner
            .as_ref()
            .and_then(|k| self.state.pending.get(k))
            .map_or(0, Vec::len)
    }
    fn account(&mut self, ui: &mut Ui) {
        ui.label(text("Облако", 30., 2, TEXT));
        ui.label(text(
            "Журнал в Supabase. Таймер и расписание остаются на этом компьютере.",
            14.,
            0,
            MUTED,
        ));
        if !self.cloud.status.is_empty() {
            ui.add_space(4.);
            Frame::new()
                .fill(LIME.gamma_multiply(0.1))
                .corner_radius(10)
                .inner_margin(Margin::symmetric(12, 7))
                .show(ui, |ui| ui.label(text(&self.cloud.status, 13., 1, LIME)));
        }
        ui.add_space(8.);
        let busy = self.cloud.busy();
        if self.cloud.owner.is_some() {
            panel(22, 22, 20).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(44., 44.), Sense::hover());
                    ui.painter().rect_filled(r, 12, LIME.gamma_multiply(0.14));
                    let initial: String = self
                        .login
                        .email
                        .chars()
                        .take(1)
                        .flat_map(char::to_uppercase)
                        .collect();
                    ui.painter().text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        initial,
                        font(18., 2),
                        LIME,
                    );
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.;
                        ui.label(text(&self.login.email, 16., 2, TEXT));
                        let pending = self.pending();
                        ui.label(text(
                            if pending > 0 {
                                format!("В очереди на отправку: {pending}")
                            } else {
                                "Всё отправлено".into()
                            },
                            13.,
                            0,
                            MUTED,
                        ));
                    });
                });
                ui.add_space(6.);
                ui.add_enabled_ui(!busy, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if primary(ui, "Синхронизировать", Icon::None, 0., 46.).clicked()
                        {
                            self.cloud.trigger()
                        }
                        if secondary(ui, "Выйти", Icon::None, 0., 46.).clicked() {
                            self.cloud.logout()
                        }
                    });
                });
            });
            if !self.state.entries.is_empty() {
                ui.add_space(4.);
                panel(22, 22, 20).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(text("Прежние записи", 15., 2, TEXT));
                    ui.label(text(
                        "Копируются вместе с заметками и пропусками. Оригиналы останутся на компьютере, повторное копирование не дублирует записи.",
                        13.,
                        0,
                        MUTED,
                    ));
                    ui.add_enabled_ui(!busy, |ui| {
                        let label = format!("Скопировать записи в аккаунт · {}", self.state.entries.len());
                        if secondary(ui, &label, Icon::None, 0., 46.).clicked() {
                            self.cloud.import(&mut self.state);
                            self.save_state()
                        }
                    });
                });
            }
            return;
        }
        panel(22, 22, 20).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(text("Подключение", 15., 2, TEXT));
            ui.label(text(
                "Можно использовать проект Tagtime. Выполни movetime.sql и добавь movetime в Exposed schemas.",
                13.,
                0,
                MUTED,
            ));
            ui.add_space(4.);
            ui.add_enabled_ui(!busy, |ui| {
                let two = ui.available_width() > 560.;
                let w = if two {
                    (ui.available_width() - 12.) / 2.
                } else {
                    ui.available_width()
                };
                {
                let fields: [(&str, &mut String, bool, &str); 4] = [
                    ("Project URL", &mut self.login.url, false, "https://<project-ref>.supabase.co"),
                    ("Publishable key или anon", &mut self.login.key, false, "sb_publishable_…"),
                    ("Email", &mut self.login.email, false, "you@example.com"),
                    ("Пароль", &mut self.cloud.password, true, ""),
                ];
                let mut it = fields.into_iter();
                while let Some(a) = it.next() {
                    let b = if two { it.next() } else { None };
                    ui.horizontal(|ui| {
                        for (label, v, secret, hint) in std::iter::once(a).chain(b) {
                            ui.vertical(|ui| {
                                ui.set_width(w);
                                field_label(ui, label);
                                ui.add(
                                    TextEdit::singleline(v)
                                        .password(secret)
                                        .font(font(15., 0))
                                        .margin(Margin::symmetric(14, 14))
                                        .min_size(vec2(w, 48.))
                                        .desired_width(w)
                                        .hint_text(text(hint, 15., 0, Color32::from_rgb(125, 131, 142))),
                                );
                            });
                        }
                    });
                }
                }
                ui.add_space(6.);
                ui.horizontal_wrapped(|ui| {
                    for (name, signup) in [("Войти", false), ("Регистрация", true)] {
                        let clicked = if signup {
                            secondary(ui, name, Icon::None, 0., 46.)
                        } else {
                            primary(ui, name, Icon::None, 120., 46.)
                        }
                        .clicked();
                        if clicked {
                            self.login.url = self.login.url.trim().trim_end_matches('/').to_lowercase();
                            self.login.key = self.login.key.trim().into();
                            self.cloud.login(ui.ctx(), self.login.clone(), signup)
                        }
                    }
                });
            });
            ui.label(text(
                "Используй только свой проект. Secret и service_role не подходят. Старые записи переносятся по кнопке после входа.",
                12.,
                0,
                MUTED,
            ));
        });
    }
    fn exercise(&mut self, ui: &mut Ui, t: i64) {
        let mut r = self.rest.take().unwrap();
        let mut action = None;
        let cfg = &self.state.cfg;
        let elapsed = ((t - r.start) / 1000).max(0);
        let left = (cfg.target - elapsed).max(0);

        // A soft green glow from the top of the window.
        let screen = ui.ctx().content_rect();
        let mut mesh = Mesh::default();
        let glow = Color32::from_rgb(40, 52, 30);
        let mid = screen.top() + screen.height() * 0.6;
        mesh.colored_vertex(screen.left_top(), glow);
        mesh.colored_vertex(screen.right_top(), glow);
        mesh.colored_vertex(pos2(screen.right(), mid), BG);
        mesh.colored_vertex(pos2(screen.left(), mid), BG);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        ui.painter().with_clip_rect(screen).add(Shape::mesh(mesh));

        let narrow = ui.available_width() < 520.;
        ui.add_space(((ui.available_height() - 640.) / 2.).max(0.));
        ScrollArea::vertical().id_salt("exercise").show(ui, |ui| {
            let w = ui.available_width().min(580.);
            ui.horizontal_top(|ui| {
                ui.add_space(((ui.available_width() - w) / 2.).max(0.));
                ui.allocate_ui_with_layout(vec2(w, 0.), Layout::top_down(Align::Min), |ui| {
                    Frame::new()
                        .fill(PANEL)
                        .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(18)))
                        .corner_radius(28)
                        .inner_margin(if narrow {
                            Margin::same(20)
                        } else {
                            Margin::symmetric(32, 30)
                        })
                        .shadow(Shadow {
                            offset: [0, 24],
                            blur: 60,
                            spread: 0,
                            color: Color32::from_black_alpha(90),
                        })
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.spacing_mut().item_spacing.y = 8.;
                            let size = if narrow { 84. } else { 112. };
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(ui.available_width() - size - 12.);
                                    Frame::new()
                                        .fill(LIME.gamma_multiply(0.1))
                                        .corner_radius(20)
                                        .inner_margin(Margin::symmetric(11, 4))
                                        .show(ui, |ui| {
                                            let tag = if r.auto {
                                                format!("{} МИН СИДЯ", cfg.interval)
                                            } else {
                                                "РАЗМИНКА".into()
                                            };
                                            ui.label(text(tag, 12., 2, LIME))
                                        });
                                    ui.label(text(
                                        "Пора встать!",
                                        if narrow { 26. } else { 34. },
                                        2,
                                        TEXT,
                                    ));
                                    ui.label(text(
                                        if left > 0 {
                                            "Разомнись и отметь, что получилось."
                                        } else {
                                            "Цель достигнута. Можно закончить или продолжить."
                                        },
                                        14.,
                                        0,
                                        MUTED,
                                    ));
                                });
                                let (rect, _) =
                                    ui.allocate_exact_size(vec2(size, size), Sense::hover());
                                let width = if narrow { 7. } else { 9. };
                                ring(
                                    ui.painter(),
                                    rect.center(),
                                    size / 2. - width / 2.,
                                    width,
                                    left as f32 / cfg.target as f32,
                                );
                                let p = ui.painter();
                                p.text(
                                    rect.center() + vec2(0., -6.),
                                    Align2::CENTER_CENTER,
                                    if left > 0 {
                                        duration(left)
                                    } else {
                                        "✓".into()
                                    },
                                    font(if narrow { 17. } else { 22. }, 2),
                                    TEXT,
                                );
                                p.text(
                                    rect.center() + vec2(0., 14.),
                                    Align2::CENTER_CENTER,
                                    format!("цель {}", duration(cfg.target)),
                                    font(if narrow { 10. } else { 11. }, 0),
                                    MUTED,
                                );
                            });
                            ui.add_space(8.);
                            ui.label(text("Что делал", 13., 1, MUTED));
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(8., 8.);
                                let mut names = EX.to_vec();
                                for name in cfg.custom.split(',').map(str::trim) {
                                    if !name.is_empty() && !names.contains(&name) {
                                        names.push(name)
                                    }
                                }
                                for name in names {
                                    let sel = name == r.name;
                                    let (fill, fg, stroke) = if sel {
                                        (LIME, INK, Stroke::new(1.0_f32, LIME))
                                    } else {
                                        (
                                            RAISED,
                                            Color32::from_rgb(228, 230, 234),
                                            Stroke::new(1.0_f32, Color32::from_white_alpha(18)),
                                        )
                                    };
                                    if button(
                                        ui,
                                        name,
                                        Icon::None,
                                        fill,
                                        fg,
                                        stroke,
                                        44.,
                                        0.,
                                        14.,
                                        12,
                                    )
                                    .clicked()
                                    {
                                        r.name = name.into();
                                        r.reps = if name == EX[0] || name == EX[3] {
                                            0
                                        } else {
                                            self.entries()
                                                .iter()
                                                .find(|e| e.name == name && e.reps > 0)
                                                .map_or(
                                                    if EX.contains(&name) { 10 } else { 0 },
                                                    |e| e.reps,
                                                )
                                        };
                                    }
                                }
                            });
                            if r.name != EX[0] && r.name != EX[3] {
                                ui.add_space(6.);
                                Frame::new()
                                    .fill(FIELD)
                                    .corner_radius(18)
                                    .inner_margin(Margin {
                                        left: 18,
                                        right: 10,
                                        top: 10,
                                        bottom: 10,
                                    })
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.set_min_height(44.);
                                            ui.label(text(
                                                "Повторения",
                                                15.,
                                                2,
                                                Color32::from_rgb(215, 217, 222),
                                            ));
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    ui.spacing_mut().item_spacing.x = 6.;
                                                    let min = if EX.contains(&r.name.as_str()) {
                                                        1
                                                    } else {
                                                        0
                                                    };
                                                    if button(
                                                        ui,
                                                        "+",
                                                        Icon::None,
                                                        RAISED,
                                                        TEXT,
                                                        Stroke::NONE,
                                                        44.,
                                                        44.,
                                                        20.,
                                                        12,
                                                    )
                                                    .clicked()
                                                    {
                                                        r.reps = (r.reps + 1).min(9999)
                                                    }
                                                    ui.scope(|ui| {
                                                        ui.style_mut().override_font_id =
                                                            Some(font(22., 2));
                                                        let v = &mut ui.visuals_mut().widgets;
                                                        for w in [&mut v.inactive, &mut v.hovered] {
                                                            w.bg_stroke = Stroke::NONE;
                                                        }
                                                        ui.add_sized(
                                                            [72., 44.],
                                                            DragValue::new(&mut r.reps)
                                                                .range(min..=9999),
                                                        );
                                                    });
                                                    if button(
                                                        ui,
                                                        "−",
                                                        Icon::None,
                                                        RAISED,
                                                        TEXT,
                                                        Stroke::NONE,
                                                        44.,
                                                        44.,
                                                        20.,
                                                        12,
                                                    )
                                                    .clicked()
                                                    {
                                                        r.reps = r.reps.saturating_sub(1).max(min)
                                                    }
                                                },
                                            );
                                        });
                                    });
                            }
                            ui.add_space(6.);
                            let full = ui.available_width();
                            let note = |ui: &mut Ui, w: f32, note: &mut String| {
                                ui.vertical(|ui| {
                                    ui.set_width(w);
                                    field_label(ui, "Заметка");
                                    text_field(ui, note, w, 200, "Необязательно");
                                });
                            };
                            let secs = |ui: &mut Ui, w: f32, s: &mut String| {
                                ui.vertical(|ui| {
                                    ui.set_width(w);
                                    field_label(ui, "Длительность, с");
                                    text_field(ui, s, w, 5, &format!("{elapsed} (авто)"));
                                });
                            };
                            if narrow {
                                note(ui, full, &mut r.note);
                                secs(ui, full.min(180.), &mut r.seconds);
                            } else {
                                ui.horizontal(|ui| {
                                    note(ui, full - 162., &mut r.note);
                                    secs(ui, 150., &mut r.seconds);
                                });
                            }
                            ui.add_space(8.);
                            if r.seconds.is_empty()
                                || r.seconds.parse::<u32>().is_ok_and(|n| n <= 86400)
                            {
                                if button(
                                    ui,
                                    "Готово, записать",
                                    Icon::Check,
                                    LIME,
                                    INK,
                                    Stroke::NONE,
                                    54.,
                                    f32::INFINITY,
                                    16.,
                                    16,
                                )
                                .clicked()
                                {
                                    action = Some(Action::Done)
                                }
                            } else {
                                ui.label(text("Введи от 0 до 86400 секунд.", 14., 2, CORAL));
                            }
                            ui.horizontal(|ui| {
                                let half = (ui.available_width() - 10.) / 2.;
                                if r.auto {
                                    if secondary(
                                        ui,
                                        &format!("Через {} мин", cfg.delay),
                                        Icon::Clock,
                                        half,
                                        46.,
                                    )
                                    .clicked()
                                    {
                                        action = Some(Action::Later)
                                    }
                                    if ghost(ui, "Пропустить", half, 46.).clicked() {
                                        action = Some(Action::Skip)
                                    }
                                } else if ghost(ui, "Отмена", f32::INFINITY, 46.).clicked() {
                                    action = Some(Action::Skip)
                                }
                            });
                        });
                });
            });
        });
        self.rest = Some(r);
        if let Some(a) = action {
            self.finish(a)
        }
    }
}
