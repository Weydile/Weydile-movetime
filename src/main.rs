#![cfg_attr(windows, windows_subsystem = "windows")]
mod cloud;
mod desktop;
mod model;
mod platform;
#[cfg(all(windows, not(test)))]
mod tray;
mod ui;
use egui::*;
use model::*;
use std::path::PathBuf;

struct Rest {
    start: i64,
    auto: bool,
    name: String,
    reps: u32,
    note: String,
    seconds: String,
}
struct App {
    state: State,
    draft: Config,
    login: Connection,
    cloud: cloud::Cloud,
    path: PathBuf,
    page: usize,
    history_page: usize,
    rest: Option<Rest>,
    window: platform::Window,
    error: bool,
}
impl App {
    fn save_state(&mut self) {
        self.error = self.state.save(&self.path).is_err();
    }
    fn entries(&self) -> &[Entry] {
        if self.cloud.owner.is_some() {
            &self.cloud.rows
        } else {
            &self.state.entries
        }
    }
    fn begin(&mut self, auto: bool) {
        if auto {
            self.window.show(&self.state.cfg)
        }
        self.rest = Some(Rest {
            start: now(),
            auto,
            name: "Просто размялся".into(),
            reps: 0,
            note: String::new(),
            seconds: String::new(),
        });
    }
    fn finish(&mut self, action: Action) {
        let Some(r) = self.rest.take() else { return };
        let t = now();
        if matches!(action, Action::Done) {
            self.cloud.enqueue(
                &mut self.state,
                Entry {
                    id: id(),
                    name: r.name,
                    time: t,
                    note: r.note,
                    seconds: r
                        .seconds
                        .parse()
                        .unwrap_or_else(|_| ((t - r.start) / 1000).max(0)),
                    reps: r.reps,
                    skipped: false,
                },
            );
        } else if r.auto && matches!(action, Action::Skip) {
            self.cloud.enqueue(
                &mut self.state,
                Entry {
                    id: id(),
                    time: t,
                    skipped: true,
                    ..Default::default()
                },
            );
        }
        if r.auto || matches!(action, Action::Done) {
            self.state.schedule(
                t,
                if matches!(action, Action::Later) {
                    self.state.cfg.delay
                } else {
                    self.state.cfg.interval
                },
            );
        }
        self.save_state();
        if r.auto {
            self.window.hide()
        }
    }
}
enum Action {
    Done,
    Skip,
    Later,
}
impl App {
    fn tick(&mut self, ctx: &Context) {
        if self.cloud.poll(ctx, &mut self.state) {
            if self.login.valid() {
                self.state.connection = self.login.clone()
            }
            self.save_state()
        }
        let t = now();
        if self.rest.is_none()
            && self.state.paused == 0
            && t >= self.state.due
            && self
                .state
                .cfg
                .allowed(&local(t).format("%H:%M").to_string())
        {
            self.begin(true)
        }
    }
}
fn main() {
    if !platform::single() {
        platform::alert("MoveTime уже запущен. Проверь панель задач или системный трей.");
        return;
    }
    let path = std::env::current_exe()
        .unwrap()
        .with_file_name("MoveTime.json");
    let Ok(state) = State::load(&path) else {
        platform::alert("Не удалось прочитать MoveTime.json. Файл оставлен без изменений.");
        return;
    };
    let result = desktop::run(state, path);
    if let Err(e) = result {
        platform::alert(&format!("MoveTime: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app() -> App {
        let state = State::default();
        App {
            draft: state.cfg.clone(),
            login: state.connection.clone(),
            state,
            cloud: Default::default(),
            path: std::env::temp_dir().join(format!("{}.json", id())),
            page: 0,
            history_page: 0,
            rest: None,
            window: platform::Window,
            error: false,
        }
    }
    #[test]
    fn automatic_skip_snooze_and_manual() {
        let mut a = app();
        a.begin(true);
        a.finish(Action::Later);
        assert!((299000..=300000).contains(&(a.state.due - now())));
        assert!(a.entries().is_empty());
        a.begin(true);
        a.finish(Action::Skip);
        assert!(a.entries()[0].skipped);
        let old = a.state.due;
        a.begin(false);
        a.finish(Action::Skip);
        assert_eq!(a.state.due, old);
        assert_eq!(a.entries().len(), 1);
        a.begin(false);
        let r = a.rest.as_mut().unwrap();
        r.name = "Отжимания".into();
        r.reps = 12;
        r.seconds = "77".into();
        a.finish(Action::Done);
        let saved = State::load(&a.path).unwrap();
        assert_eq!(saved.entries.len(), 2);
        assert_eq!(saved.entries[0].seconds, 77);
        assert_eq!(saved.entries[0].reps, 12);
        std::fs::remove_file(a.path).unwrap();
    }
    #[test]
    fn render_pages() {
        let mut a = app();
        let ctx = Context::default();
        ui::theme(&ctx);
        for page in 0..5 {
            a.page = page;
            if page == 4 {
                a.begin(true)
            }
            for w in [450., 910.] {
                let input = RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, 600.))),
                    ..Default::default()
                };
                let output = ctx.run(input, |ctx| a.draw(ctx, now()));
                assert!(!output.shapes.is_empty());
            }
        }
    }
    /// Renders every screen to target/screens/*.png for a visual check:
    /// `cargo test screenshots -- --ignored`. Set MOVETIME_FONTS to three font files
    /// (regular;semibold;bold) to replace Segoe UI outside Windows.
    #[test]
    #[ignore]
    fn screenshots() {
        use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
        let mut a = app();
        let t = now();
        let mut push = |hours: f64, name: &str, reps: u32, note: &str, seconds: i64| {
            a.state.entries.push(Entry {
                id: id(),
                time: t - (hours * 3_600_000.) as i64,
                skipped: name.is_empty(),
                name: name.into(),
                reps,
                seconds,
                note: note.into(),
            })
        };
        push(0.1, "Отжимания", 20, "", 72);
        push(0.9, "Приседания", 25, "после созвона", 100);
        push(1.7, "Прогулка", 0, "", 365);
        push(3.5, "", 0, "", 0);
        push(20., "Просто размялся", 0, "", 58);
        push(21., "Выпады", 12, "", 150);
        push(45., "Отжимания", 15, "", 60);
        push(46., "Планка", 0, "2 подхода", 90);
        a.state.cfg.custom = "Выпады, Планка".into();
        a.draft = a.state.cfg.clone();
        a.state.due = t + 32 * 60000;
        let ctx = Context::default();
        match std::env::var("MOVETIME_FONTS") {
            Ok(v) => {
                let f: Vec<&str> = v.split(';').collect();
                ui::theme_with(&ctx, [f[0], f[1], f[2]])
            }
            Err(_) => ui::theme(&ctx),
        }
        let dir = PathBuf::from("target/screens");
        std::fs::create_dir_all(&dir).unwrap();
        // One renderer for all sizes: the font atlas arrives only in the first texture delta.
        let mut renderer = EguiSoftwareRender::new(ColorFieldOrder::Rgba).with_caching(false);
        for (w, h) in [(910usize, 690usize), (450, 600)] {
            for (name, page) in [
                ("today", 0),
                ("history", 1),
                ("settings", 2),
                ("cloud", 3),
                ("break", 4),
            ] {
                a.page = page.min(3);
                if page == 4 {
                    a.begin(true);
                    a.rest.as_mut().unwrap().start = t - 13_000;
                    a.rest.as_mut().unwrap().name = "Отжимания".into();
                    a.rest.as_mut().unwrap().reps = 20;
                }
                let mut buf = vec![[0u8; 4]; w * h];
                for _ in 0..3 {
                    let input = RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            Pos2::ZERO,
                            vec2(w as f32, h as f32),
                        )),
                        ..Default::default()
                    };
                    let out = ctx.run(input, |ctx| a.draw(ctx, t));
                    let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
                    renderer.render(
                        &mut BufferMutRef::new(&mut buf, w, h),
                        &prims,
                        &out.textures_delta,
                        out.pixels_per_point,
                    );
                }
                let file = std::fs::File::create(dir.join(format!("{name}-{w}.png"))).unwrap();
                let mut enc = png::Encoder::new(file, w as u32, h as u32);
                enc.set_color(png::ColorType::Rgba);
                enc.set_depth(png::BitDepth::Eight);
                let mut writer = enc.write_header().unwrap();
                writer.write_image_data(bytemuck::cast_slice(&buf)).unwrap();
            }
            a.rest = None;
        }
    }
}
