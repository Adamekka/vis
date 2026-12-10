//! Output models hold display-ready values for the CLI and native window.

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

pub struct Game {
    pub id: i64,
    pub title: String,
    pub release_date: String,
    pub genres: String,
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
    pub status: &'static str,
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

pub struct AllItems {
    pub players: Vec<Player>,
    pub games: Vec<Game>,
    pub genres: Vec<Genre>,
    pub library: Vec<PlayerGame>,
    pub achievements: Vec<Achievement>,
}

pub struct User {
    pub username: String,
    pub role: String,
    /// Command names the role may use.
    pub actions: Vec<&'static str>,
}
