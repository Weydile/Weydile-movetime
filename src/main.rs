#![cfg_attr(windows, windows_subsystem = "windows")]
mod cloud;
mod desktop;
mod model;
mod platform;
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
}
