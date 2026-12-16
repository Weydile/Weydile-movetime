//! Single-window event loop. The reminder clock also ticks while drawing is suspended.
use super::{platform, ui, App, PathBuf, State};
use egui::{Context, ViewportId};
use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
use std::{
    error::Error,
    num::NonZeroU32,
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Icon, Theme, Window, WindowId},
};

#[cfg(all(windows, not(test)))]
type DesktopEvent = crate::tray::Action;
#[cfg(any(not(windows), test))]
type DesktopEvent = ();

struct Desktop {
    initial: Option<(State, PathBuf)>,
    active: Option<Active>,
    #[cfg(all(windows, not(test)))]
    tray: Option<tray_icon::TrayIcon>,
    #[cfg(all(windows, not(test)))]
    tray_events: winit::event_loop::EventLoopProxy<DesktopEvent>,
}
struct Active {
    window: Arc<Window>,
    app: App,
    input: egui_winit::State,
    ctx: Context,
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
    renderer: EguiSoftwareRender,
    next_tick: Instant,
    redraw: Option<Instant>,
}
fn icon() -> Result<Icon, Box<dyn Error>> {
    let mut decoder =
        png::Decoder::new(std::io::Cursor::new(include_bytes!("../icon.png"))).read_info()?;
    let mut rgba = vec![0; 64 * 64 * 4];
    decoder.next_frame(&mut rgba)?;
    Ok(Icon::from_rgba(rgba, 64, 64)?)
}
impl Active {
    fn create(el: &ActiveEventLoop, state: State, path: PathBuf) -> Result<Self, Box<dyn Error>> {
        let attrs = Window::default_attributes()
            .with_title("MoveTime")
            .with_theme(Some(Theme::Dark))
            .with_inner_size(LogicalSize::new(910., 690.))
            .with_min_inner_size(LogicalSize::new(450., 420.))
            .with_window_icon(Some(icon()?));
        #[cfg(windows)]
        let attrs = {
            use winit::platform::windows::WindowAttributesExtWindows;
            attrs.with_taskbar_icon(Some(icon()?))
        };
        let window = Arc::new(el.create_window(attrs)?);
        let display = softbuffer::Context::new(window.clone())?;
        let surface = softbuffer::Surface::new(&display, window.clone())?;
        let ctx = Context::default();
        ui::theme(&ctx);
        let input = egui_winit::State::new(
            ctx.clone(),
            ViewportId::ROOT,
            &*window,
            Some(window.scale_factor() as f32),
            Some(Theme::Dark),
            None,
        );
        let mut app = App {
            draft: state.cfg.clone(),
            login: state.connection.clone(),
            state,
            cloud: Default::default(),
            path,
            page: 0,
            history_page: 0,
            rest: None,
            window: platform::Window::new(&window),
            error: false,
        };
        app.save_state();
        window.request_redraw();
        Ok(Self {
            window,
            app,
            input,
            ctx,
            surface,
            // A mostly idle dashboard does not need extra full-resolution canvas copies.
            renderer: EguiSoftwareRender::new(ColorFieldOrder::Bgra).with_caching(false),
            next_tick: Instant::now(),
            redraw: None,
        })
    }
    fn paint(&mut self) -> Result<(), Box<dyn Error>> {
        self.redraw = None;
        if self.window.is_visible() == Some(false) || self.window.is_minimized() == Some(true) {
            return Ok(());
        }
        let size = self.window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return Ok(());
        };
        self.surface.resize(w, h)?;
        let raw = self.input.take_egui_input(&self.window);
        let out = self.ctx.run(raw, |ctx| self.app.draw(ctx, super::now()));
        self.input
            .handle_platform_output(&self.window, out.platform_output);
        let delay = out.viewport_output[&ViewportId::ROOT].repaint_delay;
        if delay < Duration::from_secs(1) {
            self.redraw = Some(Instant::now() + delay.max(Duration::from_millis(16)))
        }
        let primitives = self.ctx.tessellate(out.shapes, out.pixels_per_point);
        let mut buf = self.surface.buffer_mut()?;
        self.renderer.render(
            &mut BufferMutRef::new(
                bytemuck::cast_slice_mut(&mut buf),
                w.get() as usize,
                h.get() as usize,
            ),
            &primitives,
            &out.textures_delta,
            out.pixels_per_point,
        );
        buf.present()?;
        Ok(())
    }
}
impl ApplicationHandler<DesktopEvent> for Desktop {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if let Some((state, path)) = self.initial.take() {
            match Active::create(el, state, path) {
                Ok(a) => {
                    self.active = Some(a);
                    #[cfg(all(windows, not(test)))]
                    match crate::tray::create(self.tray_events.clone()) {
                        Ok(tray) => self.tray = Some(tray),
                        Err(error) => eprintln!("MoveTime: {error}"),
                    }
                }
                Err(e) => {
                    platform::alert(&e.to_string());
                    el.exit()
                }
            }
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(a) = &mut self.active else { return };
        match event {
            WindowEvent::CloseRequested => {
                #[cfg(all(windows, not(test)))]
                if self.tray.is_some() {
                    a.app.window.hide_to_tray();
                    return;
                }
                el.exit();
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = a.paint() {
                    platform::alert(&e.to_string());
                    el.exit()
                }
            }
            _ => {
                if a.input.on_window_event(&a.window, &event).repaint {
                    a.window.request_redraw()
                }
            }
        }
    }
    #[cfg(all(windows, not(test)))]
    fn user_event(&mut self, el: &ActiveEventLoop, event: DesktopEvent) {
        match event {
            DesktopEvent::Open => {
                if let Some(a) = &mut self.active {
                    a.app.window.open_from_tray();
                    a.window.request_redraw();
                }
            }
            DesktopEvent::Exit => el.exit(),
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let Some(a) = &mut self.active else { return };
        let now = Instant::now();
        if now >= a.next_tick {
            a.next_tick = now + Duration::from_secs(1);
            let busy = a.app.cloud.busy();
            a.app.tick(&a.ctx);
            if a.window.is_visible() == Some(false) || a.window.is_minimized() == Some(true) {
                // Release the full-screen bitmap while waiting for the next break.
                let _ = a.surface.resize(NonZeroU32::MIN, NonZeroU32::MIN);
            } else if a.app.rest.is_some() || a.app.page == 0 || busy || a.app.cloud.busy() {
                a.window.request_redraw();
            }
        }
        if a.redraw.is_some_and(|t| t <= now) {
            a.redraw = None;
            a.window.request_redraw();
        }
        el.set_control_flow(ControlFlow::WaitUntil(
            a.redraw.unwrap_or(a.next_tick).min(a.next_tick),
        ))
    }
}
pub fn run(state: State, path: PathBuf) -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::<DesktopEvent>::with_user_event().build()?;
    #[cfg(all(windows, not(test)))]
    let tray_events = event_loop.create_proxy();
    event_loop.run_app(&mut Desktop {
        initial: Some((state, path)),
        active: None,
        #[cfg(all(windows, not(test)))]
        tray: None,
        #[cfg(all(windows, not(test)))]
        tray_events,
    })?;
    Ok(())
}
