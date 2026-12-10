/// Operation kinds without their input, so callers can ask what a role may do before filling in a form.
#[derive(Clone, Copy)]
pub enum Action {
    AllItems,
    AddPlayer,
    AddGame,
    AddGameToLibrary,
    AddGenre,
    TagGame,
    AddToLibrary,
    Library,
    AddAchievement,
    Unlock,
}

impl Action {
    // Rust cannot enumerate enum variants without a macro crate, so keep this list in sync with the enum.
    pub const ALL: [Self; 10] = [
        Self::AllItems,
        Self::AddPlayer,
        Self::AddGame,
        Self::AddGameToLibrary,
        Self::AddGenre,
        Self::TagGame,
        Self::AddToLibrary,
        Self::Library,
        Self::AddAchievement,
        Self::Unlock,
    ];
}
