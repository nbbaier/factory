mod agents;
mod model;
mod policy;
mod store;
mod ui;

use gpui::{
    App, Application, Bounds, KeyBinding, Menu, MenuItem, TitlebarOptions, WindowBounds, WindowOptions, prelude::*,
    px, size,
};

use ui::{ApproveOnce, FactoryView, NewThread, Quit, ShowActivity, ShowInbox, ShowPolicy};

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.bind_keys([
            KeyBinding::new("cmd-n", NewThread, None),
            KeyBinding::new("cmd-1", ShowInbox, None),
            KeyBinding::new("cmd-2", ShowActivity, None),
            KeyBinding::new("cmd-3", ShowPolicy, None),
            KeyBinding::new("cmd-enter", ApproveOnce, None),
            KeyBinding::new("cmd-q", Quit, None),
        ]);
        cx.set_menus(vec![
            Menu { name: "Factory".into(), items: vec![MenuItem::action("Quit Factory", Quit)] },
            Menu { name: "File".into(), items: vec![MenuItem::action("New Thread", NewThread)] },
            Menu {
                name: "Go".into(),
                items: vec![
                    MenuItem::action("Inbox", ShowInbox),
                    MenuItem::action("Activity", ShowActivity),
                    MenuItem::action("Policy", ShowPolicy),
                ],
            },
            Menu { name: "Prompt".into(), items: vec![MenuItem::action("Allow Once", ApproveOnce)] },
        ]);
        let bounds = Bounds::centered(None, size(px(1180.), px(780.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions { title: Some("Factory".into()), ..Default::default() }),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| FactoryView::new(window, cx)),
        )
        .expect("open the Factory window");
        cx.on_window_closed(|cx| cx.quit()).detach();
        cx.activate(true);
    });
}
