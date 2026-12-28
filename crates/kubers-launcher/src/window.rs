//! The window: the menu, and what is shown beside it.

mod accounts;
mod by_hand;
mod chores;
mod discover;
mod filters;
mod hero;
mod installed;
mod installs;
mod instance;
mod library;
mod menu;
mod mod_page;
mod mods;
mod motion;
mod new;
mod news;
mod notice;
mod skins;
mod splash;
mod text;
mod tiles;
mod trail;
mod update;
mod ways;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::{CentralPanel, Context, Frame, Margin, Panel, RichText, Ui};
use kubers_core::Language;
use kubers_look::icon::Icon;
use kubers_look::{frame, style};

pub(crate) use self::splash::Splash;
use crate::jobs::{Asked, Wake, finished};
use crate::pictures::Pictures;
use crate::tray::Recent;
use crate::words::{Labels, Words, words};
use crate::{Account, Answer, Backend, Failure, Instance, Job, Skin};

/// How many instances the icon in the system's bar offers to play.
const RECENT: usize = 3;

#[derive(Default)]
enum Screen {
    #[default]
    Library,
    Instance(Box<instance::Page>),
    Mod(Box<mod_page::Page>),
    Discover,
    Skins,
    Accounts,
    New(new::Page),
}

impl Screen {
    /// Whether going from one to the other would change nothing.
    fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Instance(one), Self::Instance(other)) => one.folder == other.folder,
            (Self::Library, Self::Library)
            | (Self::Discover, Self::Discover)
            | (Self::Skins, Self::Skins)
            | (Self::Accounts, Self::Accounts)
            | (Self::New(_), Self::New(_)) => true,
            _ => false,
        }
    }
}

/// What is told over the screen until the player has read it.
enum Notice {
    Crash { folder: PathBuf, report: String },
    ByHand(by_hand::Downloads),
}

/// A game that is open or about to be.
struct Running {
    job: Job,
    answer: Asked<Answer<Option<String>>>,
}

pub(crate) struct Window {
    pub(crate) wake: Wake,
    /// Whether the logo is in the menu, and not on its way there.
    pub(crate) has_logo: bool,
    backend: Arc<dyn Backend>,
    words: &'static dyn Words,
    labels: &'static Labels,
    pictures: Pictures,
    screen: Screen,
    trail: trail::Trail<Screen>,
    /// Whether a text field had the keyboard in the last picture.
    is_typing: bool,
    shows_keys: bool,
    discover: discover::Page,
    popular: library::Popular,
    installed: installed::Installed,
    installs: Vec<installs::Install>,
    accounts_page: accounts::Page,
    skins_page: skins::Page,
    textures: skins::Textures,
    skins: Vec<Skin>,
    accounts: Vec<Account>,
    instances: Option<Vec<Instance>>,
    reading: Vec<((), Asked<Lists>)>,
    /// What changes something, after which all is read again.
    /// Each may have something to say once it is done.
    changes: Vec<(Option<String>, Asked<Answer<()>>)>,
    running: Vec<(PathBuf, Running)>,
    notice: Option<Notice>,
    news: news::Told,
    entrance: motion::Entrance,
    update: update::Update,
}

type Lists = (
    Answer<Vec<Account>>,
    Answer<Vec<Skin>>,
    Answer<Vec<Instance>>,
);

impl Window {
    pub(crate) fn content(&mut self, ui: &mut Ui) {
        self.heed_keys(ui.ctx());
        Panel::left("menu")
            .exact_size(220.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                Frame::new()
                    .fill(style::MENU)
                    .corner_radius(frame::left_corners(ui.ctx()))
                    .inner_margin(Margin::symmetric(14, 22)),
            )
            .show(ui, |ui| self.menu(ui));
        let edge = Frame::new().inner_margin(Margin::symmetric(28, 22));
        let below_bar = Margin {
            #[expect(clippy::cast_possible_truncation, reason = "the bar is not that high")]
            top: frame::BAR as i8 + 4,
            ..edge.inner_margin
        };
        let edge = edge.inner_margin(below_bar);
        let shown = CentralPanel::default().frame(edge).show(ui, |ui| {
            self.arrows(ui);
            // Taken out while it is shown, so that it can change the window.
            let mut screen = std::mem::take(&mut self.screen);
            let mut entrance = std::mem::take(&mut self.entrance);
            entrance.show(ui, |ui| match &mut screen {
                Screen::Library => self.library(ui),
                Screen::Discover => self.discover(ui),
                Screen::Skins => self.skins(ui),
                Screen::Accounts => self.accounts(ui),
                Screen::Instance(page) => self.instance(ui, page),
                Screen::Mod(page) => self.mod_page(ui, page),
                Screen::New(page) => self.new_instance(ui, page),
            });
            self.entrance = entrance;
            self.screen = screen;
        });
        self.tell_news(ui.ctx(), shown.response.rect);
        self.follow_trail(ui.ctx());
    }

    pub(crate) fn new(language: Language, backend: Arc<dyn Backend>) -> Self {
        let words = words(language);
        let mut window = Self {
            wake: Wake::default(),
            has_logo: true,
            backend,
            words,
            labels: words.labels(),
            pictures: Pictures::default(),
            screen: Screen::Library,
            trail: trail::Trail::default(),
            is_typing: false,
            shows_keys: false,
            discover: discover::Page::default(),
            popular: library::Popular::default(),
            installed: installed::Installed::default(),
            installs: Vec::new(),
            accounts_page: accounts::Page::default(),
            skins_page: skins::Page::default(),
            textures: skins::Textures::default(),
            skins: Vec::new(),
            accounts: Vec::new(),
            instances: None,
            reading: Vec::new(),
            changes: Vec::new(),
            running: Vec::new(),
            notice: None,
            news: news::Told::default(),
            entrance: motion::Entrance::default(),
            update: update::Update::default(),
        };
        window.read();
        window.look_for_update();
        window
    }

    /// Reads accounts, skins and instances again.
    fn read(&mut self) {
        self.installed.refresh();
        let all = self.trail.others().chain([&mut self.screen]);
        for screen in all {
            if let Screen::Instance(page) = screen {
                page.refresh();
            }
        }
        let backend = self.backend.clone();
        let asked = Asked::new(&self.wake, move || {
            (backend.accounts(), backend.skins(), backend.instances())
        });
        self.reading.push(((), asked));
    }

    /// Has the backend change something, and reads all again after.
    fn change(&mut self, change: impl FnOnce(&dyn Backend) -> Answer<()> + Send + 'static) {
        self.changes.push((None, self.start(change)));
    }

    /// As [`Window::change`], for what takes a while: says when it is done.
    fn change_and_tell(
        &mut self,
        done: String,
        change: impl FnOnce(&dyn Backend) -> Answer<()> + Send + 'static,
    ) {
        self.news.working(self.labels.copying.to_owned());
        self.changes.push((Some(done), self.start(change)));
    }

    fn start(
        &self,
        change: impl FnOnce(&dyn Backend) -> Answer<()> + Send + 'static,
    ) -> Asked<Answer<()>> {
        let backend = self.backend.clone();
        Asked::new(&self.wake, move || change(backend.as_ref()))
    }

    /// Takes in what has been done meanwhile. Tells whether something goes on
    /// that should be looked at again soon.
    pub(crate) fn collect(&mut self) -> bool {
        for ((), (accounts, skins, instances)) in finished(&mut self.reading) {
            match accounts {
                Ok(accounts) => self.accounts = accounts,
                Err(failure) => self.fail(&failure),
            }
            match skins {
                Ok(skins) => self.skins = skins,
                Err(failure) => self.fail(&failure),
            }
            match instances {
                Ok(instances) => self.instances = Some(instances),
                Err(failure) => {
                    self.instances.get_or_insert_default();
                    self.fail(&failure);
                }
            }
        }
        for (news, done) in finished(&mut self.changes) {
            match (done, news) {
                (Err(failure), _) => self.fail(&failure),
                (Ok(()), Some(news)) => self.news.good(news),
                (Ok(()), None) => {}
            }
            self.read();
        }
        let mut ended = Vec::new();
        for (folder, running) in std::mem::take(&mut self.running) {
            match running.answer.take() {
                Ok(answer) => ended.push((folder, answer)),
                Err(answer) => {
                    let job = running.job;
                    self.running.push((folder, Running { job, answer }));
                }
            }
        }
        for (folder, answer) in ended {
            match answer {
                Ok(None) | Err(Failure::Cancelled) => {}
                Ok(Some(report)) => self.notice = Some(Notice::Crash { folder, report }),
                Err(failure) => {
                    if failure == Failure::NoAccount {
                        self.go(Screen::Accounts);
                    }
                    self.fail(&failure);
                }
            }
            self.pictures.refresh();
            self.read();
        }
        let is_installing = self.collect_installs();
        let is_waiting = self.collect_by_hand();
        self.collect_update() || is_installing || is_waiting || !self.running.is_empty()
    }

    /// Gets ready for a window that is about to open.
    pub(crate) fn enter(&mut self, ctx: &Context) {
        self.wake.set(Some(ctx.clone()));
        // The ones there are belong to the window before.
        self.pictures = Pictures::default();
        self.textures = skins::Textures::default();
    }

    /// Forgets what the player has seen, now that the window is closed.
    pub(crate) fn leave(&mut self) {
        self.wake.set(None);
        self.notice = None;
        self.news = news::Told::default();
        self.entrance.skip();
    }

    /// Whether there is something that the player has to know of.
    pub(crate) fn has_to_tell(&self) -> bool {
        self.notice.is_some() || self.news.is_bad()
    }

    /// The instances played last, and whether each is open.
    pub(crate) fn recent(&self) -> Vec<Recent> {
        let instances = self.instances.iter().flatten().take(RECENT);
        let recent = instances.map(|instance| Recent {
            folder: instance.folder.clone(),
            name: instance.name.clone(),
            is_running: self.is_running(&instance.folder),
        });
        recent.collect()
    }

    fn is_running(&self, folder: &Path) -> bool {
        self.running.iter().any(|(running, _)| running == folder)
    }

    pub(crate) fn play(&mut self, folder: &Path) {
        if self.is_running(folder) || self.is_updating() {
            return;
        }
        self.news.clear();
        let job = Job::default();
        let (backend, own, own_folder) = (self.backend.clone(), job.clone(), folder.to_owned());
        let answer = Asked::new(&self.wake, move || backend.play(&own_folder, &own));
        self.running
            .push((folder.to_owned(), Running { job, answer }));
    }

    /// Closes the game of an instance, or calls off getting it ready.
    fn stop(&self, folder: &Path) {
        let mut running = self.running.iter();
        if let Some((_, own)) = running.find(|(running, _)| running == folder) {
            own.job.progress.cancel();
        }
    }
}

/// Tells that there is nothing here, in the middle of the room for it.
fn nothing(ui: &mut Ui, icon: Icon, title: &str, about: &str) {
    ui.add_space((ui.available_height() * 0.22).min(150.0));
    ui.vertical_centered(|ui| {
        library::badge(ui, icon, 76.0, style::KUBERS);
        ui.add_space(6.0);
        ui.label(style::heading(title, 20.0));
        ui.label(soft(about));
        ui.add_space(8.0);
    });
}

fn soft(text: impl Into<String>) -> RichText {
    style::soft(text, 13.0)
}

/// Text on one line, cut off where the room ends, that lets clicks through.
fn label(text: RichText) -> eframe::egui::Label {
    eframe::egui::Label::new(text).truncate().selectable(false)
}
