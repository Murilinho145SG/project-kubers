//! kubers between its windows. Closing one leaves kubers in the system's bar,
//! where it goes on with what it was doing: following a game, or downloading.
//!
//! On Wayland a window can be neither hidden nor brought to the front by its
//! program. So it is really closed, and another one shows the same [`Window`].

use std::env;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use eframe::egui::{Context, IconData, Ui, Vec2, ViewportBuilder, ViewportCommand, Visuals, vec2};
use eframe::{App, NativeOptions};
use kubers_core::Language;
use kubers_look::{frame, stack, style};

use crate::jobs::Wake;
use crate::tray::Tray;
use crate::window::{Splash, Window};
use crate::words::words;
use crate::{Backend, LauncherError, door};

/// How often to look how far a download is.
const LOOK_AGAIN: Duration = Duration::from_millis(100);
/// How often to look for what has ended while there is no window.
const LOOK_HIDDEN: Duration = Duration::from_millis(500);
const ICON: u16 = 128;

/// What the player asks for from outside the window.
#[derive(Debug, Clone)]
#[cfg_attr(
    not(target_os = "linux"),
    expect(dead_code, reason = "only the icon and a second launcher ask")
)]
pub(crate) enum Ask {
    Open,
    Play(PathBuf),
    Quit,
}

/// The way to ask from any thread.
#[derive(Clone)]
#[cfg_attr(
    not(target_os = "linux"),
    expect(dead_code, reason = "only the icon and a second launcher ask")
)]
pub(crate) struct Asks {
    send: Sender<Ask>,
    wake: Wake,
}

impl Asks {
    pub(crate) fn new(send: Sender<Ask>, wake: Wake) -> Self {
        Self { send, wake }
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn ask(&self, ask: Ask) {
        // Nobody listens any more only when kubers is about to end.
        let _ = self.send.send(ask);
        self.wake.wake();
    }
}

/// What to do once a window is closed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Next {
    Hide,
    Reopen,
    Quit,
}

/// How the player left the last window.
struct Shape {
    size: Vec2,
    is_maximized: bool,
}

pub(crate) fn open(
    language: Language,
    folder: &Path,
    backend: Arc<dyn Backend>,
) -> Result<(), LauncherError> {
    let mut window = Window::new(language, backend);
    let (send, heard) = channel();
    let asks = Asks::new(send, window.wake.clone());
    if !door::enter(folder, asks.clone()) {
        return Ok(());
    }
    let mut tray = Tray::new(words(language), asks);
    let mut shape = Shape {
        size: vec2(1160.0, 760.0),
        is_maximized: false,
    };
    let mut splash = Some(Splash::default());
    loop {
        let mut next = Next::Hide;
        show(Shown {
            window: &mut window,
            tray: &mut tray,
            heard: &heard,
            splash: splash.take(),
            shape: &mut shape,
            next: &mut next,
        })?;
        if next == Next::Reopen {
            continue;
        }
        window.leave();
        if next == Next::Quit || !tray.is_seen() || !hide(&mut window, &mut tray, &heard) {
            return Ok(());
        }
    }
}

/// Goes on without a window until one is needed. Tells whether it is, for the
/// player may also quit.
fn hide(window: &mut Window, tray: &mut Tray, heard: &Receiver<Ask>) -> bool {
    loop {
        match heard.recv_timeout(LOOK_HIDDEN) {
            Ok(Ask::Open) => return true,
            Ok(Ask::Play(folder)) => window.play(&folder),
            Ok(Ask::Quit) | Err(RecvTimeoutError::Disconnected) => return false,
            Err(RecvTimeoutError::Timeout) => {}
        }
        window.collect();
        tray.offer(window.recent());
        if window.is_updated() {
            return false;
        }
        if window.has_to_tell() {
            return true;
        }
    }
}

/// Opens a window, and returns once it is closed.
fn show(shown: Shown<'_>) -> Result<(), LauncherError> {
    let icon = IconData {
        rgba: stack::picture(ICON),
        width: ICON.into(),
        height: ICON.into(),
    };
    let options = NativeOptions {
        viewport: frame::undecorated(
            ViewportBuilder::default()
                .with_title("kubers")
                .with_app_id("kubers")
                .with_icon(icon)
                .with_inner_size(shown.shape.size)
                .with_maximized(shown.shape.is_maximized)
                .with_min_inner_size(vec2(860.0, 560.0)),
        ),
        ..NativeOptions::default()
    };
    eframe::run_native(
        "kubers",
        options,
        Box::new(move |creation| {
            style::apply(&creation.egui_ctx);
            shown.window.enter(&creation.egui_ctx);
            Ok(Box::new(shown))
        }),
    )
    .map_err(|error| LauncherError(error.to_string()))
}

/// A window while it is open.
struct Shown<'a> {
    window: &'a mut Window,
    tray: &'a mut Tray,
    heard: &'a Receiver<Ask>,
    splash: Option<Splash>,
    shape: &'a mut Shape,
    next: &'a mut Next,
}

impl App for Shown<'_> {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        frame::CLEAR
    }

    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        while let Ok(ask) = self.heard.try_recv() {
            match ask {
                Ask::Open if env::var_os("WAYLAND_DISPLAY").is_some() => {
                    self.close(ctx, Next::Reopen);
                }
                Ask::Open => {
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                }
                Ask::Play(folder) => self.window.play(&folder),
                Ask::Quit => self.close(ctx, Next::Quit),
            }
        }
        if self.window.collect() {
            ctx.request_repaint_after(LOOK_AGAIN);
        }
        if self.window.is_updated() {
            self.close(ctx, Next::Quit);
        }
        self.tray.offer(self.window.recent());
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.remember(&ctx);
        self.window.has_logo = self.splash.is_none();
        let reveals = self.splash.as_ref().map_or(1.0, Splash::reveals);
        frame::show(ui, |ui| {
            if reveals > 0.0 {
                ui.multiply_opacity(reveals);
                self.window.content(ui);
            }
        });
        match &mut self.splash {
            Some(splash) if !splash.is_over() => {
                let news = self.window.opening_news();
                if splash.paint(&ctx, news.as_ref()) {
                    self.window.open_now();
                }
            }
            _ => {
                self.splash = None;
                self.window.open_now();
                self.window.notice(&ctx);
            }
        }
    }
}

impl Shown<'_> {
    fn close(&mut self, ctx: &Context, next: Next) {
        *self.next = next;
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    /// Notes how large the window is, for the next one.
    fn remember(&mut self, ctx: &Context) {
        self.shape.is_maximized = ctx.input(|input| input.viewport().maximized == Some(true));
        if !self.shape.is_maximized {
            self.shape.size = ctx.viewport_rect().size();
        }
    }
}
