use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};

use camino::Utf8Path;

#[macro_use] extern crate log;

pub mod data;
pub mod game;
mod hooks;
pub mod labels;
pub mod offsets;
mod pending;
pub mod preview;
pub mod scenes;
pub mod screen;

pub const REQUIRED_FILES: &[&str] = &[
    "config.json",
    "ui/layout/menu/arcadia/arcadia/layout.arc",
    "ui/layout/menu/arcadia/arcadia_top/layout.arc",
    "ui/layout/menu/arcadia/arcadia_config/layout.arc",
    "ui/layout/menu/arcadia/arcadia_loglevel/layout.arc",
    "ui/layout/menu/arcadia/arcadia_workspace/layout.arc",
    "ui/layout/menu/arcadia/arcadia_changelog/layout.arc",
    "ui/message/msg_menu.xmsbt",
];

pub fn missing_resources(root: &Utf8Path) -> Vec<String> {
    REQUIRED_FILES
        .iter()
        .filter(|file| !root.join(file).exists())
        .map(|file| (*file).to_string())
        .collect()
}

pub use pending::Request;

static PENDING: Mutex<pending::Pending<data::changelog::MainEntry>> = Mutex::new(pending::Pending::new());

pub fn show_changelog(notes: data::changelog::MainEntry, offer_update: bool) {
    let mut pending = PENDING.lock().unwrap();

    if offer_update {
        pending.offer(notes)
    } else {
        pending.show_notes(notes)
    }
}

pub fn take_changelog_choice() -> Option<bool> {
    PENDING.lock().unwrap().take_choice()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UpdateProgress {
    Idle,
    Downloading,
    Failed,
}

static UPDATE_PROGRESS: Mutex<UpdateProgress> = Mutex::new(UpdateProgress::Idle);

pub fn update_progress() -> UpdateProgress {
    *UPDATE_PROGRESS.lock().unwrap()
}

pub fn set_update_progress(progress: UpdateProgress) {
    *UPDATE_PROGRESS.lock().unwrap() = progress;
}

pub(crate) fn has_installed_notes() -> bool {
    PENDING.lock().unwrap().has_installed_notes()
}

pub(crate) fn has_offer() -> bool {
    PENDING.lock().unwrap().has_offer()
}

pub(crate) fn take_pending_notes() -> Option<(data::changelog::MainEntry, bool)> {
    PENDING.lock().unwrap().take_notes()
}

pub(crate) fn set_changelog_choice(update: bool) {
    PENDING.lock().unwrap().set_choice(update);
}

pub fn request(request: Request) {
    PENDING.lock().unwrap().request(request);
}

fn requested() -> bool {
    PENDING.lock().unwrap().requested()
}

fn take_request() -> Option<Request> {
    PENDING.lock().unwrap().take_request()
}

pub fn open_from_menu() -> bool {
    hooks::leave_main_menu()
}

static INSTALLED: AtomicBool = AtomicBool::new(false);

pub fn installed() -> bool {
    INSTALLED.load(Ordering::Acquire)
}

pub fn install() {
    let _ = offsets::scene_queue_push_front();

    skyline::install_hooks!(hooks::scene_queue_push_front, hooks::menu_sequence_scene_on_enter, hooks::menu_sequence_scene_push_main_menu);

    INSTALLED.store(true, Ordering::Release);
}
