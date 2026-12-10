use std::{
    fs, io,
    path::{Path, PathBuf},
};

use chrono::Utc;
use serde::{Deserialize, Serialize};

use super::models::*;

use crate::{
    app_error::AppError,
    domain::{
        Achievement, Game, GameGenre, Genre, NewAchievement, NewGame, NewGenre, NewPlayer, Player,
        PlayerLibrary, Storage,
    },
};

/// Keeps the whole library in memory and saves it after each change. It performs no
/// relationship or uniqueness checks; only PostgreSQL enforces those.
pub struct JsonStorage {
    target: SaveTarget,
    data: Snapshot,
}

enum SaveTarget {
    File(PathBuf),
    Transaction,
}

#[derive(Clone, Default, Deserialize, Serialize)]
struct Snapshot {
    players: Vec<StoredPlayer>,
    games: Vec<StoredGame>,
    genres: Vec<StoredGenre>,
    game_genres: Vec<StoredGameGenre>,
    player_games: Vec<StoredPlayerGame>,
    achievements: Vec<StoredAchievement>,
    player_achievements: Vec<StoredPlayerAchievement>,
}

impl JsonStorage {
    pub fn open(path: &Path) -> Result<Self, AppError> {
        let storage = match fs::read_to_string(path) {
            Ok(json) => Self {
                target: SaveTarget::File(path.to_owned()),
                data: serde_json::from_str(&json)?,
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let storage = Self {
                    target: SaveTarget::File(path.to_owned()),
                    data: Snapshot::default(),
                };
                storage.write()?;
                storage
            }
            Err(error) => return Err(error.into()),
        };
        Ok(storage)
    }

    fn write(&self) -> Result<(), AppError> {
        let SaveTarget::File(path) = &self.target else {
            // Transaction writes stay in memory until the outer storage saves the complete snapshot.
            return Ok(());
        };
        fs::write(path, serde_json::to_string_pretty(&self.data)?)?;
        Ok(())
    }

    fn update<R>(&mut self, change: impl FnOnce(&mut Snapshot) -> R) -> Result<R, AppError> {
        let result = change(&mut self.data);
        self.write()?;
        Ok(result)
    }
}

// There is no deletion operation, so the largest stored ID is enough to keep IDs increasing.
fn next_id(ids: impl Iterator<Item = i64>) -> i64 {
    ids.max().unwrap_or(0) + 1
}

impl Storage for JsonStorage {
    type Transaction<'a> = Self;

    fn transaction<'a, R>(
        &'a mut self,
        operation: impl FnOnce(&mut Self::Transaction<'a>) -> Result<R, AppError>,
    ) -> Result<R, AppError> {
        // Changes go to a copy, so a failed operation leaves the stored library untouched.
        let mut storage = Self {
            target: SaveTarget::Transaction,
            data: self.data.clone(),
        };
        let result = operation(&mut storage)?;
        self.data = storage.data;
        self.write()?;
        Ok(result)
    }

    fn add_player(&mut self, player: NewPlayer) -> Result<i64, AppError> {
        let PlayerValues { username, email } = player.into();
        self.update(|data| {
            let id = next_id(data.players.iter().map(|player| player.id));
            data.players.push(StoredPlayer {
                id,
                username,
                email,
            });
            id
        })
    }

    fn players(&mut self) -> Result<Vec<Player>, AppError> {
        // New records get the next largest ID, so stored order is already ID order.
        Ok(self
            .data
            .players
            .iter()
            .cloned()
            .map(Player::from)
            .collect())
    }

    fn add_game(&mut self, game: NewGame) -> Result<i64, AppError> {
        let GameValues {
            title,
            release_date,
        } = game.into();
        self.update(|data| {
            let id = next_id(data.games.iter().map(|game| game.id));
            data.games.push(StoredGame {
                id,
                title,
                release_date,
            });
            id
        })
    }

    fn games(&mut self) -> Result<Vec<Game>, AppError> {
        Ok(self
            .data
            .games
            .iter()
            .map(|game| {
                let mut genres: Vec<_> = self
                    .data
                    .game_genres
                    .iter()
                    .filter(|tag| tag.game_id == game.id)
                    // Writes are unchecked, so a tag pointing at a missing genre is skipped.
                    .filter_map(|tag| {
                        let genre = self
                            .data
                            .genres
                            .iter()
                            .find(|genre| genre.id == tag.genre_id)?;
                        Some(genre.name.clone())
                    })
                    .collect();
                genres.sort();
                Game::from(GameView {
                    record: game.clone(),
                    genres,
                })
            })
            .collect())
    }

    fn add_genre(&mut self, genre: NewGenre) -> Result<i64, AppError> {
        let GenreValues { name } = genre.into();
        self.update(|data| {
            let id = next_id(data.genres.iter().map(|genre| genre.id));
            data.genres.push(StoredGenre { id, name });
            id
        })
    }

    fn genres(&mut self) -> Result<Vec<Genre>, AppError> {
        Ok(self.data.genres.iter().cloned().map(Genre::from).collect())
    }

    fn tag_game(&mut self, tag: GameGenre) -> Result<(), AppError> {
        let tag = StoredGameGenre::from(tag);
        self.update(|data| {
            data.game_genres.push(tag);
        })
    }

    fn add_to_library(&mut self, player_id: i64, game_id: i64) -> Result<(), AppError> {
        self.update(|data| {
            data.player_games.push(StoredPlayerGame {
                player_id,
                game_id,
                added_at: Utc::now().to_rfc3339(),
            });
        })
    }

    fn library(&mut self, player_id: i64) -> Result<PlayerLibrary, AppError> {
        let player = self
            .data
            .players
            .iter()
            .find(|player| player.id == player_id)
            .ok_or("Player not found. Use all-items to list IDs.")?
            .clone();
        let mut entries: Vec<_> = self
            .data
            .player_games
            .iter()
            .filter(|entry| entry.player_id == player_id)
            // Writes are unchecked, so an entry pointing at a missing game is skipped.
            .filter_map(|entry| {
                let game = self
                    .data
                    .games
                    .iter()
                    .find(|game| game.id == entry.game_id)?;
                Some(PlayerGameView {
                    record: entry.clone(),
                    title: game.title.clone(),
                    achievements: self
                        .data
                        .achievements
                        .iter()
                        .filter(|achievement| achievement.game_id == entry.game_id)
                        .map(|achievement| LibraryAchievementView {
                            record: achievement.clone(),
                            unlocked: self.data.player_achievements.iter().any(|unlock| {
                                unlock.player_id == player_id
                                    && unlock.achievement_id == achievement.id
                            }),
                        })
                        .collect(),
                })
            })
            .collect();
        entries.sort_by_key(|entry| entry.record.game_id);
        Ok(PlayerLibraryView { player, entries }.into())
    }

    fn add_achievement(
        &mut self,
        game_id: i64,
        achievement: NewAchievement,
    ) -> Result<i64, AppError> {
        let AchievementValues {
            name,
            description,
            points,
        } = achievement.into();
        self.update(|data| {
            let id = next_id(data.achievements.iter().map(|achievement| achievement.id));
            data.achievements.push(StoredAchievement {
                id,
                game_id,
                name,
                description,
                points,
            });
            id
        })
    }

    fn achievements(&mut self) -> Result<Vec<Achievement>, AppError> {
        let mut achievements: Vec<_> = self
            .data
            .achievements
            .iter()
            // Writes are unchecked, so an achievement pointing at a missing game is skipped.
            .filter(|achievement| {
                self.data
                    .games
                    .iter()
                    .any(|game| game.id == achievement.game_id)
            })
            .cloned()
            .map(Achievement::from)
            .collect();
        achievements.sort_by_key(|achievement| (achievement.game_id, achievement.id));
        Ok(achievements)
    }

    fn unlock(&mut self, player_id: i64, achievement_id: i64) -> Result<(), AppError> {
        self.update(|data| {
            data.player_achievements.push(StoredPlayerAchievement {
                player_id,
                achievement_id,
            });
        })
    }
}

impl From<io::Error> for AppError {
    fn from(error: io::Error) -> Self {
        Self(format!("Could not access the JSON library: {error}"))
    }
}

impl From<serde_json::Error> for AppError {
    fn from(error: serde_json::Error) -> Self {
        Self(format!("Invalid JSON library: {error}"))
    }
}
