use super::{
    Action, AllItems, GameGenre, NewAchievement, NewGame, NewGenre, NewPlayer, PlayerLibrary,
};

pub enum Operation {
    AllItems,
    AddPlayer(NewPlayer),
    AddGame(NewGame),
    AddGameToLibrary {
        player_id: i64,
        game: NewGame,
        genre_ids: Vec<i64>,
        achievements: Vec<NewAchievement>,
    },
    AddGenre(NewGenre),
    TagGame(GameGenre),
    AddToLibrary {
        player_id: i64,
        game_id: i64,
    },
    Library {
        player_id: i64,
    },
    AddAchievement {
        game_id: i64,
        achievement: NewAchievement,
    },
    Unlock {
        player_id: i64,
        achievement_id: i64,
    },
}

impl Operation {
    pub fn action(&self) -> Action {
        match self {
            Self::AllItems => Action::AllItems,
            Self::AddPlayer(_) => Action::AddPlayer,
            Self::AddGame(_) => Action::AddGame,
            Self::AddGameToLibrary { .. } => Action::AddGameToLibrary,
            Self::AddGenre(_) => Action::AddGenre,
            Self::TagGame(_) => Action::TagGame,
            Self::AddToLibrary { .. } => Action::AddToLibrary,
            Self::Library { .. } => Action::Library,
            Self::AddAchievement { .. } => Action::AddAchievement,
            Self::Unlock { .. } => Action::Unlock,
        }
    }
}

pub enum Outcome {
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
