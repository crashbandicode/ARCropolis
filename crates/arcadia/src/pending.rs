#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    Hub,
    ModManager,
    Config,
    Changelog,
}

pub struct Pending<N> {
    request: Option<Request>,
    notes: Option<(N, bool)>,
    choice: Option<bool>,
}

impl<N> Default for Pending<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<N> Pending<N> {
    pub const fn new() -> Self {
        Pending {
            request: None,
            notes: None,
            choice: None,
        }
    }

    pub fn request(&mut self, request: Request) {
        self.request = Some(request);
    }

    pub fn requested(&self) -> bool {
        self.request.is_some()
    }

    pub fn take_request(&mut self) -> Option<Request> {
        self.request.take()
    }

    pub fn show_notes(&mut self, notes: N) {
        self.notes = Some((notes, false));
        self.choice = None;
        self.request = Some(Request::Changelog);
    }

    pub fn offer(&mut self, notes: N) {
        self.notes = Some((notes, true));
        self.choice = None;
        self.request = Some(Request::Changelog);
    }

    pub fn has_installed_notes(&self) -> bool {
        self.notes.is_some()
    }

    pub fn has_offer(&self) -> bool {
        matches!(self.notes, Some((_, true)))
    }

    pub fn take_notes(&mut self) -> Option<(N, bool)> {
        self.notes.take()
    }

    pub fn set_choice(&mut self, update: bool) {
        self.choice = Some(update);
    }

    pub fn take_choice(&mut self) -> Option<bool> {
        self.choice.take()
    }
}

pub const HOW_TO_PLAY_SCENE: &str = "HowToPlayScene";

pub const TITLE_SCENE: &str = "TitleScene";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takeover {
    No,
    Instead,
    Before,
}

pub fn takeover(target: &str, requested: impl Fn() -> bool, help_entry: impl FnOnce() -> bool) -> Takeover {
    match target {
        HOW_TO_PLAY_SCENE if requested() || help_entry() => Takeover::Instead,
        TITLE_SCENE if requested() => Takeover::Before,
        _ => Takeover::No,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    Hub,
    OfferThenHub,
    InstalledNotes,
    ModManager,
    Config,
    Close,
}

pub fn entry(request: Option<Request>, installed_notes: bool, _offer: bool) -> Entry {
    match request {
        None | Some(Request::Hub) => Entry::Hub,
        Some(Request::ModManager) => Entry::ModManager,
        Some(Request::Config) => Entry::Config,
        Some(Request::Changelog) if installed_notes => Entry::InstalledNotes,
        Some(Request::Changelog) => Entry::Close,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_update_offer_does_not_take_over_the_title_push() {
        let mut pending = Pending::new();
        pending.offer("notes");
        assert_eq!(takeover(TITLE_SCENE, || pending.requested(), || false), Takeover::No);
        assert_eq!(takeover(HOW_TO_PLAY_SCENE, || pending.requested(), || false), Takeover::No);
    }

    #[test]
    fn an_update_offer_opens_first_when_the_player_opens_the_menus() {
        let mut pending = Pending::new();
        pending.offer("notes");
        assert_eq!(entry(None, pending.has_installed_notes(), pending.has_offer()), Entry::OfferThenHub);
        assert_eq!(entry(Some(Request::Hub), pending.has_installed_notes(), pending.has_offer()), Entry::OfferThenHub);
        assert_eq!(entry(Some(Request::Hub), false, false), Entry::Hub);
    }

    #[test]
    fn installed_update_notes_still_come_before_the_title() {
        let mut pending = Pending::new();
        pending.show_notes("notes");
        assert_eq!(takeover(TITLE_SCENE, || pending.requested(), || false), Takeover::Before);
        assert_eq!(takeover("MainMenuScene", || pending.requested(), || true), Takeover::No);
        let request = pending.take_request();
        assert_eq!(entry(request, pending.has_installed_notes(), pending.has_offer()), Entry::InstalledNotes);
        assert_eq!(pending.take_notes(), Some(("notes", false)));
        assert_eq!(entry(Some(Request::Changelog), pending.has_installed_notes(), pending.has_offer()), Entry::Close);
    }
}
