//! The icon in the system's bar, which keeps kubers at hand without a window.

use std::path::PathBuf;

/// An instance that the icon's menu offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Recent {
    pub(crate) folder: PathBuf,
    pub(crate) name: String,
    pub(crate) is_running: bool,
}

#[cfg(target_os = "linux")]
pub(crate) use self::linux::Tray;
#[cfg(not(target_os = "linux"))]
pub(crate) use self::none::Tray;

#[cfg(target_os = "linux")]
mod linux {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use ksni::blocking::{Handle, TrayMethods};
    use ksni::menu::{MenuItem, StandardItem};
    use ksni::{Icon, OfflineReason};
    use kubers_look::stack;

    use super::Recent;
    use crate::stay::{Ask, Asks};
    use crate::words::Words;

    const SIDE: u16 = 64;

    pub(crate) struct Tray {
        icon: Option<Handle<Item>>,
        is_seen: Arc<AtomicBool>,
        recent: Vec<Recent>,
    }

    impl Tray {
        /// Puts the icon there. Systems without a bar for it may get one
        /// later, as GNOME does from an extension.
        pub(crate) fn new(words: &'static dyn Words, asks: Asks) -> Self {
            let is_seen = Arc::new(AtomicBool::new(true));
            let item = Item {
                words,
                asks,
                is_seen: is_seen.clone(),
                recent: Vec::new(),
            };
            Self {
                // Without D-Bus there is no icon, and closing the window ends
                // kubers as it always did.
                icon: item.assume_sni_available(true).spawn().ok(),
                is_seen,
                recent: Vec::new(),
            }
        }

        /// Whether the player can get kubers back by it.
        pub(crate) fn is_seen(&self) -> bool {
            self.icon.is_some() && self.is_seen.load(Ordering::Relaxed)
        }

        /// Changes what the menu offers to play.
        pub(crate) fn offer(&mut self, recent: Vec<Recent>) {
            if self.recent == recent {
                return;
            }
            if let Some(icon) = &self.icon {
                let recent = recent.clone();
                icon.update(|item| item.recent = recent);
            }
            self.recent = recent;
        }
    }

    struct Item {
        words: &'static dyn Words,
        asks: Asks,
        is_seen: Arc<AtomicBool>,
        recent: Vec<Recent>,
    }

    impl ksni::Tray for Item {
        fn id(&self) -> String {
            "kubers".into()
        }

        fn title(&self) -> String {
            "kubers".into()
        }

        fn icon_pixmap(&self) -> Vec<Icon> {
            let mut data = stack::picture(SIDE);
            // Opacity comes first here.
            for point in data.as_chunks_mut::<4>().0 {
                point.rotate_right(1);
            }
            vec![Icon {
                width: SIDE.into(),
                height: SIDE.into(),
                data,
            }]
        }

        fn activate(&mut self, _: i32, _: i32) {
            self.asks.ask(Ask::Open);
        }

        fn menu(&self) -> Vec<MenuItem<Self>> {
            let labels = self.words.labels();
            let mut menu = vec![
                line(labels.open_kubers.into(), Ask::Open),
                MenuItem::Separator,
            ];
            for recent in &self.recent {
                menu.push(if recent.is_running {
                    let label = self.words.is_open(&recent.name);
                    StandardItem {
                        label: plain(&label),
                        enabled: false,
                        ..StandardItem::default()
                    }
                    .into()
                } else {
                    let label = self.words.play(&recent.name);
                    line(plain(&label), Ask::Play(recent.folder.clone()))
                });
            }
            if !self.recent.is_empty() {
                menu.push(MenuItem::Separator);
            }
            menu.push(line(labels.quit.into(), Ask::Quit));
            menu
        }

        fn watcher_online(&self) {
            self.is_seen.store(true, Ordering::Relaxed);
        }

        fn watcher_offline(&self, _: OfflineReason) -> bool {
            self.is_seen.store(false, Ordering::Relaxed);
            // It comes back, as after the screen was locked.
            true
        }
    }

    /// Menus take a single `_` for the mark of a shortcut.
    fn plain(label: &str) -> String {
        label.replace('_', "__")
    }

    fn line(label: String, ask: Ask) -> MenuItem<Item> {
        StandardItem {
            label,
            activate: Box::new(move |item: &mut Item| item.asks.ask(ask.clone())),
            ..StandardItem::default()
        }
        .into()
    }
}

/// Windows and macOS have such a bar too, but there kubers has no icon in it
/// yet, so closing the window ends it.
#[cfg(not(target_os = "linux"))]
mod none {
    use super::Recent;
    use crate::stay::Asks;
    use crate::words::Words;

    pub(crate) struct Tray;

    impl Tray {
        pub(crate) fn new(_: &'static dyn Words, _: Asks) -> Self {
            Self
        }

        #[expect(
            clippy::unused_self,
            reason = "it is the same as where there is an icon"
        )]
        pub(crate) fn is_seen(&self) -> bool {
            false
        }

        #[expect(
            clippy::unused_self,
            reason = "it is the same as where there is an icon"
        )]
        pub(crate) fn offer(&mut self, _: Vec<Recent>) {}
    }
}
