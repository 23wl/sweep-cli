use eframe::egui::{Context, IconData, ViewportCommand};
use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder,
    menu::{Menu, MenuEvent, MenuItem},
};

pub struct Tray {
    _icon: TrayIcon,
    hidden: bool,
}
impl Tray {
    pub fn new(
        icon: IconData,
        cc: &eframe::CreationContext,
        toggle: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let RawWindowHandle::Win32(window) = cc.window_handle()?.as_raw() else {
            return Err("missing Windows handle".into());
        };
        let hwnd = window.hwnd.get();
        let menu = Menu::new();
        for (id, title) in [
            ("open", "Open Sweep"),
            ("toggle", "Pause/Resume Auto-Watch"),
            ("quit", "Quit"),
        ] {
            menu.append(&MenuItem::with_id(id, title, true, None))?;
        }
        let icon = TrayIconBuilder::new()
            .with_tooltip("Sweep")
            .with_menu(Box::new(menu))
            .with_icon(Icon::from_rgba(icon.rgba, icon.width, icon.height)?)
            .build()?;
        // Hidden windows may receive no redraws. Handle the native menu directly.
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            dispatch(hwnd, &event.id.0, &toggle)
        }));
        Ok(Self {
            _icon: icon,
            hidden: false,
        })
    }
    pub fn update(&mut self, ctx: &Context) {
        if !self.hidden && ctx.input(|i| i.viewport().minimized == Some(true)) {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            self.hidden = true;
        }
        if ctx.input(|i| i.viewport().minimized == Some(false)) {
            self.hidden = false;
        }
    }
}
#[allow(unsafe_code)]
fn dispatch(hwnd: isize, action: &str, toggle: &impl Fn()) {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let hwnd = hwnd as *mut _;
    // SAFETY: the tray menu runs on the GUI thread while its window exists.
    // Only scalar commands are posted. No borrowed data crosses the event loop.
    unsafe {
        match action {
            "open" => {
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
            }
            "toggle" => toggle(),
            "quit" => {
                ShowWindow(hwnd, SW_RESTORE);
                PostMessageW(hwnd, WM_CLOSE, 0, 0);
            }
            _ => {}
        }
    }
}
