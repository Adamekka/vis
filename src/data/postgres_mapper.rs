//! Decodes named SQL columns into data models before mapping them to domain models.
//! `Row::get` panics on a column mismatch, which only a programming error can cause.

use postgres::Row;

use crate::app_error::AppError;

use super::models::*;

impl From<Row> for StoredPlayer {
    fn from(row: Row) -> Self {
        Self {
            id: row.get("id"),
            username: row.get("username"),
            email: row.get("email"),
        }
    }
}

impl From<Row> for StoredGenre {
    fn from(row: Row) -> Self {
        Self {
            id: row.get("id"),
            name: row.get("name"),
        }
    }
}

impl From<&Row> for StoredAchievement {
    fn from(row: &Row) -> Self {
        Self {
            id: row.get("id"),
            game_id: row.get("game_id"),
            name: row.get("name"),
            description: row.get("description"),
            points: row.get("points"),
        }
    }
}

impl From<Row> for GameView {
    fn from(row: Row) -> Self {
        Self {
            record: StoredGame {
                id: row.get("id"),
                title: row.get("title"),
                release_date: row.get("release_date"),
            },
            genres: row.get("genres"),
        }
    }
}

impl TryFrom<Vec<Row>> for PlayerLibraryView {
    type Error = AppError;

    fn try_from(rows: Vec<Row>) -> Result<Self, Self::Error> {
        // The query starts from the player, so no rows means the player does not exist.
        let first = rows
            .first()
            .ok_or("Player not found. Use all-items to list IDs.")?;
        let player = StoredPlayer {
            id: first.get("player_id"),
            username: first.get("username"),
            email: first.get("email"),
        };
        let mut entries: Vec<PlayerGameView> = Vec::new();
        for row in &rows {
            // A LEFT JOIN preserves an existing player even when their library is empty.
            let Some(game_id) = row.get::<_, Option<i64>>("game_id") else {
                continue;
            };
            // ORDER BY game ID keeps each game's achievement rows together without duplicating the game.
            if entries
                .last()
                .is_none_or(|entry| entry.record.game_id != game_id)
            {
                entries.push(PlayerGameView {
                    record: StoredPlayerGame {
                        player_id: row.get("player_id"),
                        game_id,
                        added_at: row.get("added_at"),
                    },
                    title: row.get("title"),
                    achievements: Vec::new(),
                });
            }
            if row.get::<_, Option<i64>>("id").is_some() {
                let achievement = LibraryAchievementView {
                    record: StoredAchievement::from(row),
                    unlocked: row.get("unlocked"),
                };
                entries
                    .last_mut()
                    .expect("the current game was inserted before its achievements")
                    .achievements
                    .push(achievement);
            }
        }
        Ok(Self { player, entries })
    }
}
