use super::*;
use chrono::Datelike;
const LIME: Color32 = Color32::from_rgb(200, 245, 106);
const BG: Color32 = Color32::from_rgb(17, 18, 20);
const PANEL: Color32 = Color32::from_rgb(28, 30, 35);
const INK: Color32 = Color32::from_rgb(24, 31, 18);
const MUTED: Color32 = Color32::from_rgb(168, 175, 188);
const VIOLET: Color32 = Color32::from_rgb(184, 172, 255);
const CORAL: Color32 = Color32::from_rgb(255, 165, 133);
const EX: [&str; 4] = ["Просто размялся", "Отжимания", "Приседания", "Прогулка"];
pub fn theme(ctx: &Context) {
    ctx.set_theme(Theme::Dark);
    let mut v = Visuals::dark();
    v.panel_fill = BG;
    v.override_text_color = Some(Color32::from_gray(240));
    v.selection.bg_fill = Color32::from_rgb(67, 89, 46);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(43, 46, 53);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = vec2(9., 10.);
        s.spacing.button_padding = vec2(15., 9.);
        s.spacing.interact_size.y = 32.;
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(16.));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(16.));
    });
}
fn card(color: Color32) -> Frame {
    Frame::new().fill(color).corner_radius(18).inner_margin(18)
}
fn btn(ui: &mut Ui, name: &str, primary: bool) -> bool {
    let (bg, fg) = if primary {
        (LIME, INK)
    } else {
        (Color32::from_rgb(43, 46, 53), Color32::WHITE)
    };
    ui.add(
        Button::new(RichText::new(name).color(fg).strong())
            .fill(bg)
            .corner_radius(10),
    )
    .clicked()
}
fn athlete(p: &Painter, c: Pos2) {
    let pt = |x, y| c + vec2(x, y);
    p.circle_filled(c, 96., Color32::from_rgb(178, 225, 86));
    let line = |a, b, w: f32| p.line_segment([a, b], Stroke::new(w, INK));
    line(pt(-100., 86.), pt(112., 86.), 2.);
    for (x, dx) in [(-61., -18.), (66., 18.)] {
        line(pt(x * 0.2, 16.), pt(x, 78.), 21.);
        line(pt(x, 79.), pt(x + dx, 80.), 11.);
    }
    line(pt(-17., -36.), pt(-51., -28.), 14.);
    line(pt(-51., -28.), pt(-83., -5.), 13.);
    line(pt(5., -38.), pt(-25., -68.), 14.);
    line(pt(-25., -68.), pt(-68., -77.), 13.);
    p.circle_filled(pt(-40., -49.), 14., INK);
    p.add(Shape::convex_polygon(
        vec![pt(-32., -34.), pt(-2., -48.), pt(26., 14.), pt(-24., 20.)],
        VIOLET,
        Stroke::new(2_f32, INK),
    ));
    for x in [-16., -7.] {
        line(pt(x, -5.), pt(x + 6., -21.), 4.);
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
fn journal(ui: &mut Ui, rows: &[Entry], all: bool) {
    if rows.is_empty() {
        ui.colored_label(MUTED, "Здесь появятся разминки и пропуски.");
        return;
    }
    let mut last = None;
    for row in rows {
        let date = local(row.time);
        if all && last != Some(date.date_naive()) {
            last = Some(date.date_naive());
            ui.add_space(4.);
            ui.strong(date.format("%d.%m.%Y").to_string());
        }
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(MUTED, date.format("%H:%M").to_string());
            let color = if row.skipped {
                CORAL
            } else if row.name == EX[1] {
                VIOLET
            } else {
                LIME
            };
            ui.colored_label(color, "•");
            ui.strong(if row.skipped {
                "Пропуск"
            } else {
                &row.name
            });
            if row.reps > 0 {
                ui.label(format!("× {}", row.reps));
            }
            if !row.note.is_empty() {
                ui.colored_label(MUTED, &row.note);
            }
            if !row.skipped {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.colored_label(MUTED, duration(row.seconds))
                });
            }
        });
        ui.separator();
    }
}
impl App {
    pub fn draw(&mut self, ctx: &Context, t: i64) {
        CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(22))
            .show(ctx, |ui| {
                if self.error {
                    ui.colored_label(CORAL, "Ошибка записи MoveTime.json. Проверь права доступа.");
                }
                if self.rest.is_some() {
                    self.exercise(ui, t);
                    return;
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("//").strong().size(29.).color(LIME));
                    ui.label(RichText::new("MoveTime").strong().size(23.));
                    ui.add_space((ui.available_width() - 625.).max(0.));
                    let cloud = if self.cloud.owner.is_some() {
                        if self.pending() > 0 {
                            "В очереди"
                        } else {
                            "В облаке"
                        }
                    } else {
                        "Облако"
                    };
                    for (i, label) in ["Сегодня", "История", "Настройки", cloud]
                        .iter()
                        .enumerate()
                    {
                        if btn(ui, label, self.page == i) {
                            self.page = i
                        }
                    }
                });
                ui.add_space(8.);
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
                    });
            });
    }
    fn home(&mut self, ui: &mut Ui, t: i64) {
        let open = self
            .state
            .cfg
            .allowed(&local(t).format("%H:%M").to_string());
        let paused = self.state.paused > 0;
        let left = if paused {
            self.state.paused
        } else {
            (self.state.due - t).max(0)
        };
        card(LIME).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let rect = ui.max_rect();
            if rect.width() > 620. {
                athlete(ui.painter(), pos2(rect.right() - 133., rect.top() + 93.))
            }
            ui.spacing_mut().item_spacing.y = 4.;
            ui.colored_label(
                INK,
                if paused {
                    "•   Таймер на паузе".into()
                } else if open {
                    "•   До разминки".into()
                } else {
                    format!("Тихие часы до {}", self.state.cfg.from)
                },
            );
            let label = if !open && !paused {
                "—:—".into()
            } else {
                duration((left + 999) / 1000)
            };
            ui.label(RichText::new(label).size(70.).strong().color(INK));
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(135., 6.), Sense::hover());
                ui.painter()
                    .rect_filled(r, 3, Color32::from_black_alpha(35));
                let f = (1. - left as f32 / (self.state.cfg.interval * 60000) as f32).clamp(0., 1.);
                ui.painter().rect_filled(
                    Rect::from_min_size(r.min, vec2(r.width() * f, 6.)),
                    3,
                    INK,
                );
                let msg = if open && !paused {
                    format!("Следующая в {}", local(self.state.due).format("%H:%M"))
                } else {
                    format!("Интервал {} мин", self.state.cfg.interval)
                };
                ui.colored_label(INK, msg);
            });
            ui.add_space(8.);
            ui.horizontal_wrapped(|ui| {
                if btn(ui, "▶   Размяться сейчас", false) {
                    self.begin(false)
                }
                if btn(
                    ui,
                    if paused {
                        "Продолжить"
                    } else {
                        "Пауза"
                    },
                    false,
                ) {
                    self.state.pause(t);
                    self.save_state()
                }
            });
        });
        let today = local(t).date_naive();
        let rows = self.entries();
        let end = rows.partition_point(|e| local(e.time).date_naive() == today);
        let [done, push, miss] = stats(&rows[..end], 0);
        let weekly = stats(rows, t - 7 * 86400000)[0];
        let boxes = [
            ("Разминки", done, LIME),
            ("Отжимания", push, VIOLET),
            ("Пропуски", miss, CORAL),
            ("За 7 дней", weekly, LIME),
        ];
        let n = if ui.available_width() > 580. { 4 } else { 2 };
        for chunk in boxes.chunks(n) {
            ui.columns(n, |cols| {
                for (col, (name, x, color)) in cols.iter_mut().zip(chunk) {
                    card(PANEL).show(col, |ui| {
                        ui.set_width(ui.available_width());
                        ui.colored_label(MUTED, *name);
                        ui.label(
                            RichText::new(x.to_string())
                                .color(*color)
                                .size(28.)
                                .strong(),
                        );
                    });
                }
            });
        }
        ui.add_space(4.);
        ui.heading("Сегодня");
        journal(ui, &rows[..end.min(5)], false);
    }
    fn history(&mut self, ui: &mut Ui, t: i64) {
        let rows = self.entries();
        let [count, push, miss] = stats(rows, t - 7 * 86400000);
        ui.heading("История");
        ui.colored_label(MUTED,format!("За 7 дней    ·    Разминки  {count}    ·    Отжимания  {push}    ·    Пропуски  {miss}"));
        let today = local(t).date_naive();
        let monday = today - chrono::Days::new(today.weekday().num_days_from_monday() as u64);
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
        card(PANEL).show(ui, |ui| {
            ui.columns(7, |cols| {
                for (i, u) in cols.iter_mut().enumerate() {
                    let h = 4. + 50. * week[i] as f32 / (*week.iter().max().unwrap()).max(1) as f32;
                    u.vertical_centered(|u| {
                        u.label(week[i].to_string());
                        let (r, _) = u.allocate_exact_size(vec2(26., 54.), Sense::hover());
                        u.painter().rect_filled(
                            Rect::from_min_max(pos2(r.left(), r.bottom() - h), r.max),
                            4,
                            if week[i] > 0 { LIME } else { MUTED },
                        );
                        u.label(["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Вс"][i]);
                    });
                }
            });
        });
        // Bound egui layout and text cache costs even for years of history.
        let pages = rows.len().div_ceil(50).max(1);
        let index = self.history_page.min(pages - 1);
        let mut next = index;
        if pages > 1 {
            ui.horizontal(|ui| {
                if btn(ui, "Новее", false) {
                    next = index.saturating_sub(1)
                }
                ui.label(format!("{} / {}", index + 1, pages));
                if btn(ui, "Старее", false) {
                    next = (index + 1).min(pages - 1)
                }
            });
        }
        journal(ui, &rows[index * 50..rows.len().min(index * 50 + 50)], true);
        self.history_page = next;
    }
    fn settings(&mut self, ui: &mut Ui) {
        ui.heading("Настройки");
        let c = &mut self.draft;
        card(PANEL).show(ui, |ui| {
            ui.set_width(ui.available_width());
            Grid::new("settings").spacing([22., 10.]).show(ui, |ui| {
                for (label, val, max, min) in [
                    ("Интервал, мин", &mut c.interval, 720, 1),
                    ("Отложить, мин", &mut c.delay, 120, 1),
                    ("Цель, сек", &mut c.target, 3600, 5),
                ] {
                    ui.label(label);
                    ui.add(DragValue::new(val).range(min..=max));
                    ui.end_row();
                }
                for (label, val) in [("Напоминать с", &mut c.from), ("До", &mut c.until)]
                {
                    ui.label(label);
                    ui.add(TextEdit::singleline(val).desired_width(90.).char_limit(5));
                    ui.end_row();
                }
            });
            ui.colored_label(MUTED, "Формат ЧЧ:ММ. Одинаковое время — круглосуточно.");
            ui.checkbox(&mut c.big, "Разворачивать на весь рабочий стол");
            ui.checkbox(&mut c.sound, "Системный звук");
            ui.label("Свои упражнения через запятую");
            ui.add(
                TextEdit::singleline(&mut c.custom)
                    .desired_width(f32::INFINITY)
                    .char_limit(180),
            );
        });
        if !c.valid() {
            ui.colored_label(CORAL, "Проверь время и интервалы.");
            return;
        }
        if btn(ui, "Сохранить и перезапустить таймер", true) {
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
        ui.heading("Журнал в Supabase");
        ui.colored_label(MUTED, &self.cloud.status);
        card(PANEL).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if self.cloud.owner.is_some() {
                ui.strong(&self.login.email);
                ui.label(format!(
                    "В очереди: {}. Таймер и расписание остаются на компьютере.",
                    self.pending()
                ));
                ui.add_enabled_ui(!self.cloud.busy(), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if btn(ui, "Синхронизировать", true) {
                            self.cloud.trigger()
                        }
                        if btn(ui, "Выйти", false) {
                            self.cloud.logout()
                        }
                    });
                    if !self.state.entries.is_empty() {
                        ui.label("Включая заметки и пропуски. Оригиналы останутся на компьютере.");
                        if btn(
                            ui,
                            &format!(
                                "Скопировать записи в аккаунт · {}",
                                self.state.entries.len()
                            ),
                            false,
                        ) {
                            self.cloud.import(&mut self.state);
                            self.save_state()
                        }
                    }
                });
            } else {
                ui.label(concat!(
                    "Можно подключить проект Tagtime. ",
                    "Выполни movetime.sql и добавь movetime в Exposed schemas."
                ));
                ui.add_enabled_ui(!self.cloud.busy(), |ui| {
                    for (label, v, secret) in [
                        ("Project URL", &mut self.login.url, false),
                        ("Publishable key или anon", &mut self.login.key, false),
                        ("Email", &mut self.login.email, false),
                        ("Пароль", &mut self.cloud.password, true),
                    ] {
                        ui.label(label);
                        ui.add(
                            TextEdit::singleline(v)
                                .password(secret)
                                .desired_width(f32::INFINITY),
                        );
                    }
                    ui.horizontal_wrapped(|ui| {
                        for (name, signup) in [("Войти", false), ("Регистрация", true)]
                        {
                            if btn(ui, name, !signup) {
                                self.login.url =
                                    self.login.url.trim().trim_end_matches('/').to_lowercase();
                                self.login.key = self.login.key.trim().into();
                                self.cloud.login(ui.ctx(), self.login.clone(), signup)
                            }
                        }
                    });
                });
                ui.colored_label(MUTED, "Старые записи переносятся по кнопке.");
            }
        });
    }
    fn exercise(&mut self, ui: &mut Ui, t: i64) {
        let mut r = self.rest.take().unwrap();
        let mut action = None;
        let cfg = &self.state.cfg;
        let elapsed = ((t - r.start) / 1000).max(0);
        let left = (cfg.target - elapsed).max(0);
        ui.add_space(((ui.available_height() - 490.) / 2.).max(0.));
        ScrollArea::vertical().id_salt("exercise").show(ui, |ui| {
            let w = ui.available_width().min(560.);
            ui.horizontal_top(|ui| {
                ui.add_space(((ui.available_width() - w) / 2. - 9.).max(0.));
                ui.allocate_ui_with_layout(vec2(w, 0.), Layout::top_down(Align::Min), |ui| {
                    card(PANEL).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Пора встать!").size(29.).strong());
                            ui.label(RichText::new(duration(left)).size(28.).color(LIME));
                        });
                        ui.add(
                            ProgressBar::new(1. - left as f32 / cfg.target as f32)
                                .fill(LIME)
                                .desired_height(6.),
                        );
                        ui.label(if left > 0 {
                            "Разомнись и отметь, что получилось."
                        } else {
                            "Цель достигнута. Можно закончить или продолжить."
                        });
                        ui.horizontal_wrapped(|ui| {
                            let mut names = EX.to_vec();
                            for name in cfg.custom.split(',').map(str::trim) {
                                if !name.is_empty() && !names.contains(&name) {
                                    names.push(name)
                                }
                            }
                            for name in names {
                                if btn(ui, name, name == r.name) {
                                    r.name = name.into();
                                    r.reps = if name == EX[0] || name == EX[3] {
                                        0
                                    } else {
                                        self.entries()
                                            .iter()
                                            .find(|e| e.name == name && e.reps > 0)
                                            .map_or(if EX.contains(&name) { 10 } else { 0 }, |e| {
                                                e.reps
                                            })
                                    };
                                }
                            }
                        });
                        if r.name != EX[0] && r.name != EX[3] {
                            ui.horizontal(|ui| {
                                let min = if EX.contains(&r.name.as_str()) { 1 } else { 0 };
                                ui.label("Повторения");
                                if btn(ui, "−", false) {
                                    r.reps = r.reps.saturating_sub(1).max(min)
                                }
                                ui.add(DragValue::new(&mut r.reps).range(min..=9999));
                                if btn(ui, "+", false) {
                                    r.reps = (r.reps + 1).min(9999)
                                }
                            });
                        }
                        ui.label("Заметка");
                        ui.add(
                            TextEdit::singleline(&mut r.note)
                                .desired_width(f32::INFINITY)
                                .char_limit(200),
                        );
                        ui.horizontal(|ui| {
                            ui.label("Длительность, с");
                            ui.add(
                                TextEdit::singleline(&mut r.seconds)
                                    .hint_text(format!("{elapsed} (авто)"))
                                    .desired_width(120.),
                            );
                        });
                        if r.seconds.is_empty()
                            || r.seconds.parse::<u32>().is_ok_and(|n| n <= 86400)
                        {
                            if btn(ui, "Готово, записать", true) {
                                action = Some(Action::Done)
                            }
                        } else {
                            ui.colored_label(CORAL, "Введи от 0 до 86400 секунд.");
                        }
                        ui.horizontal_wrapped(|ui| {
                            if r.auto && btn(ui, &format!("Через {} мин", cfg.delay), false)
                            {
                                action = Some(Action::Later)
                            }
                            if btn(
                                ui,
                                if r.auto {
                                    "Пропустить"
                                } else {
                                    "Отмена"
                                },
                                false,
                            ) {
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
