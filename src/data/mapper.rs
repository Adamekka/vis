//! Maps persisted records and write values across the data/domain boundary.

use crate::domain;

use super::models::*;

impl From<StoredPlayer> for domain::Player {
    fn from(value: StoredPlayer) -> Self {
        Self {
            id: value.id,
            username: value.username,
            email: value.email,
        }
    }
}

impl From<StoredGenre> for domain::Genre {
    fn from(value: StoredGenre) -> Self {
        Self {
            id: value.id,
            name: value.name,
        }
    }
}

impl From<StoredAchievement> for domain::Achievement {
    fn from(value: StoredAchievement) -> Self {
        Self {
            id: value.id,
            game_id: value.game_id,
            name: value.name,
            description: value.description,
            points: value.points,
        }
    }
}

impl From<GameView> for domain::Game {
    fn from(value: GameView) -> Self {
        Self {
            id: value.record.id,
            title: value.record.title,
            release_date: value.record.release_date,
            genres: value.genres,
        }
    }
}

impl From<PlayerGameView> for domain::PlayerGame {
    fn from(value: PlayerGameView) -> Self {
        Self {
            player_id: value.record.player_id,
            game_id: value.record.game_id,
            added_at: value.record.added_at,
            title: value.title,
            achievements: value.achievements.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<LibraryAchievementView> for domain::LibraryAchievement {
    fn from(value: LibraryAchievementView) -> Self {
        Self {
            achievement: value.record.into(),
            unlocked: value.unlocked,
        }
    }
}

impl From<PlayerLibraryView> for domain::PlayerLibrary {
    fn from(value: PlayerLibraryView) -> Self {
        Self {
            player: value.player.into(),
            entries: value.entries.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<domain::NewPlayer> for PlayerValues {
    fn from(value: domain::NewPlayer) -> Self {
        let (username, email) = value.into_parts();
        Self { username, email }
    }
}

impl From<domain::NewGame> for GameValues {
    fn from(value: domain::NewGame) -> Self {
        let (title, release_date) = value.into_parts();
        Self {
            title,
            release_date,
        }
    }
}

impl From<domain::NewGenre> for GenreValues {
    fn from(value: domain::NewGenre) -> Self {
        let name = value.into_name();
        Self { name }
    }
}

impl From<domain::NewAchievement> for AchievementValues {
    fn from(value: domain::NewAchievement) -> Self {
        let (name, description, points) = value.into_parts();
        Self {
            name,
            description,
            points,
        }
    }
}

impl From<domain::GameGenre> for StoredGameGenre {
    fn from(value: domain::GameGenre) -> Self {
        Self {
            game_id: value.game_id,
            genre_id: value.genre_id,
        }
    }
}
