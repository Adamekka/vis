//! Service requests and results have their own types so callers do not depend on domain entities.

pub enum Request {
    AllItems,
    AddPlayer {
        username: String,
        email: String,
    },
    AddGame {
        title: String,
        release_date: String,
    },
    AddGameToLibrary {
        player_id: i64,
        title: String,
        release_date: String,
        genre_ids: Vec<i64>,
        achievements: Vec<NewAchievement>,
    },
    AddGenre {
        name: String,
    },
    TagGame {
        game_id: i64,
        genre_id: i64,
    },
    AddToLibrary {
        player_id: i64,
        game_id: i64,
    },
    Library {
        player_id: i64,
    },
    AddAchievement {
        game_id: i64,
        name: String,
        description: String,
        points: i32,
    },
    Unlock {
        player_id: i64,
        achievement_id: i64,
    },
}

pub enum Response {
    AllItems(AllItems),
    Created(i64),
    GameAddedToLibrary {
        player_id: i64,
        game_id: i64,
        genre_ids: Vec<i64>,
        achievement_ids: Vec<i64>,
    },
    GenreAssigned,
    AddedToLibrary,
    Library(PlayerLibrary),
    AchievementUnlocked,
}

pub struct Player {
    pub id: i64,
    pub username: String,
    pub email: String,
}

pub struct PlayerListing {
    pub id: i64,
    pub username: String,
    pub email: Email,
}

pub enum Email {
    Visible(String),
    Hidden,
}

pub struct Game {
    pub id: i64,
    pub title: String,
    pub release_date: String,
    pub genres: Vec<String>,
}

pub struct Genre {
    pub id: i64,
    pub name: String,
}

pub struct PlayerGame {
    pub player_id: i64,
    pub game_id: i64,
    pub title: String,
    pub added_at: String,
    pub achievements: Vec<LibraryAchievement>,
}

pub struct LibraryAchievement {
    pub achievement: Achievement,
    pub unlocked: bool,
}

pub struct PlayerLibrary {
    pub player: Player,
    pub entries: Vec<PlayerGame>,
}

pub struct Achievement {
    pub id: i64,
    pub game_id: i64,
    pub name: String,
    pub description: String,
    pub points: i32,
}

pub struct NewAchievement {
    pub name: String,
    pub description: String,
    pub points: i32,
}

pub struct AllItems {
    pub players: Vec<PlayerListing>,
    pub games: Vec<Game>,
    pub genres: Vec<Genre>,
    pub library: Vec<PlayerGame>,
    pub achievements: Vec<Achievement>,
}

pub struct User {
    pub username: String,
    pub role: Role,
    /// Actions the role may use; player-scoped input is still checked when a request runs.
    pub actions: Vec<Action>,
}

pub enum Role {
    Admin,
    Player { player_id: i64 },
}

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
