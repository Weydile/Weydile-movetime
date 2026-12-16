use std::error::Error;

use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};
use winit::event_loop::EventLoopProxy;

pub enum Action {
    Open,
    Exit,
}

pub fn create(events: EventLoopProxy<Action>) -> Result<TrayIcon, Box<dyn Error>> {
    let icon = Icon::from_resource(1, Some((32, 32)))?;
    let menu = Menu::new();
    let open = MenuItem::new("Открыть", true, None);
    let exit = MenuItem::new("Выход", true, None);
    menu.append_items(&[&open, &exit])?;
    let tray = TrayIconBuilder::new()
        .with_icon(icon)
        .with_tooltip("MoveTime")
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()?;

    let icon_events = events.clone();
    TrayIconEvent::set_event_handler(Some(move |event| {
        if matches!(
            event,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
        ) {
            let _ = icon_events.send_event(Action::Open);
        }
    }));
    let open_id = open.id().clone();
    let exit_id = exit.id().clone();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if event.id == open_id {
            let _ = events.send_event(Action::Open);
        } else if event.id == exit_id {
            let _ = events.send_event(Action::Exit);
        }
    }));

    Ok(tray)
}
