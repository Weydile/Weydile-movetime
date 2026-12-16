#![cfg_attr(windows, windows_subsystem = "windows")]
mod cloud;
mod model;
mod platform;
mod ui;
use eframe::egui::*;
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
    rest: Option<Rest>,
    window: platform::Window,
    error: bool,
}
impl App {
    fn save_state(&mut self) {
        self.error = self.state.save(&self.path).is_err();
        self.window.arm(&self.state, self.rest.is_some());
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
        self.window.arm(&self.state, true)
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
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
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
        self.draw(ctx, t);
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
    }
}
fn main() {
    if !platform::single() {
        platform::alert("MoveTime уже запущен. Проверь панель задач.");
        return;
    }
    let path = std::env::current_exe()
        .unwrap()
        .with_file_name("MoveTime.json");
    let Ok(state) = State::load(&path) else {
        platform::alert("Не удалось прочитать MoveTime.json. Файл оставлен без изменений.");
        return;
    };
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([910., 690.])
            .with_min_inner_size([450., 420.])
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../icon.png")).unwrap()),
        centered: true,
        ..Default::default()
    };
    let result = eframe::run_native(
        "MoveTime",
        options,
        Box::new(move |cc| {
            ui::theme(&cc.egui_ctx);
            let mut app = App {
                draft: state.cfg.clone(),
                login: state.connection.clone(),
                state,
                cloud: Default::default(),
                path,
                page: 0,
                rest: None,
                window: platform::Window::new(cc),
                error: false,
            };
            app.save_state();
            Ok(Box::new(app))
        }),
    );
    if let Err(e) = result {
        platform::alert(&format!("MoveTime: {e}"))
    }
}
