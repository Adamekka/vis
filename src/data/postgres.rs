use std::error::Error;

use postgres::{Client, GenericClient, NoTls, Transaction};

use crate::{
    app_error::AppError,
    domain::{
        Achievement, Game, GameGenre, Genre, NewAchievement, NewGame, NewGenre, NewPlayer, Player,
        PlayerLibrary, Storage,
    },
};

use super::models::*;

pub struct PostgresStorage<C = Client> {
    db: C,
}

impl PostgresStorage {
    pub fn connect(database_url: &str) -> Result<Self, AppError> {
        let db = Client::connect(database_url, NoTls).map_err(|error| {
            AppError(format!(
                "Could not connect to PostgreSQL: {}",
                AppError::from(error)
            ))
        })?;
        Ok(Self { db })
    }
}

impl<C: GenericClient> Storage for PostgresStorage<C> {
    type Transaction<'a>
        = PostgresStorage<Transaction<'a>>
    where
        Self: 'a;

    fn transaction<'a, R>(
        &'a mut self,
        operation: impl FnOnce(&mut Self::Transaction<'a>) -> Result<R, AppError>,
    ) -> Result<R, AppError> {
        let mut storage = PostgresStorage {
            db: self.db.transaction()?,
        };
        // Dropping an uncommitted transaction rolls back, including early returns from the callback.
        let result = operation(&mut storage)?;
        storage.db.commit()?;
        Ok(result)
    }

    fn add_player(&mut self, player: NewPlayer) -> Result<i64, AppError> {
        let PlayerValues { username, email } = player.into();
        Ok(self
            .db
            .query_one(
                "INSERT INTO player (username, email) VALUES ($1, $2) RETURNING id",
                &[&username, &email],
            )?
            .get(0))
    }

    fn players(&mut self) -> Result<Vec<Player>, AppError> {
        Ok(self
            .db
            .query("SELECT id, username, email FROM player ORDER BY id", &[])?
            .into_iter()
            .map(|row| Player::from(StoredPlayer::from(row)))
            .collect())
    }

    fn add_game(&mut self, game: NewGame) -> Result<i64, AppError> {
        let GameValues {
            title,
            release_date,
        } = game.into();
        Ok(self
            .db
            .query_one(
                "INSERT INTO game (title, release_date) VALUES ($1, $2::text::date) RETURNING id",
                &[&title, &release_date],
            )?
            .get(0))
    }

    fn games(&mut self) -> Result<Vec<Game>, AppError> {
        Ok(self
            .db
            .query(
                "SELECT g.id, g.title, g.release_date::text,
                ARRAY(SELECT genre.name FROM game_genre gg JOIN genre ON genre.id = gg.genre_id
                      WHERE gg.game_id = g.id ORDER BY genre.name) AS genres
             FROM game g ORDER BY g.id",
                &[],
            )?
            .into_iter()
            .map(|row| Game::from(GameView::from(row)))
            .collect())
    }

    fn add_genre(&mut self, genre: NewGenre) -> Result<i64, AppError> {
        let GenreValues { name } = genre.into();
        Ok(self
            .db
            .query_one(
                "INSERT INTO genre (name) VALUES ($1) RETURNING id",
                &[&name],
            )?
            .get(0))
    }

    fn genres(&mut self) -> Result<Vec<Genre>, AppError> {
        Ok(self
            .db
            .query("SELECT id, name FROM genre ORDER BY id", &[])?
            .into_iter()
            .map(|row| Genre::from(StoredGenre::from(row)))
            .collect())
    }

    fn tag_game(&mut self, tag: GameGenre) -> Result<(), AppError> {
        let tag = StoredGameGenre::from(tag);
        self.db.execute(
            "INSERT INTO game_genre (game_id, genre_id) VALUES ($1, $2)",
            &[&tag.game_id, &tag.genre_id],
        )?;
        Ok(())
    }

    fn add_to_library(&mut self, player_id: i64, game_id: i64) -> Result<(), AppError> {
        // The schema defaults added_at to the current time.
        self.db.execute(
            "INSERT INTO player_game (player_id, game_id) VALUES ($1, $2)",
            &[&player_id, &game_id],
        )?;
        Ok(())
    }

    fn library(&mut self, player_id: i64) -> Result<PlayerLibrary, AppError> {
        // Starting from the player distinguishes an empty library from a missing player in one query.
        let rows = self.db.query(
            "SELECT p.id AS player_id, p.username, p.email,
                    pg.game_id, g.title, pg.added_at::text,
                    a.id, a.name, a.description, a.points,
                    pa.achievement_id IS NOT NULL AS unlocked
             FROM player p
             LEFT JOIN player_game pg ON pg.player_id = p.id
             LEFT JOIN game g ON g.id = pg.game_id
             LEFT JOIN achievement a ON a.game_id = g.id
             LEFT JOIN player_achievement pa ON pa.achievement_id = a.id AND pa.player_id = p.id
             WHERE p.id = $1 ORDER BY pg.game_id, a.id",
            &[&player_id],
        )?;
        PlayerLibraryView::try_from(rows).map(Into::into)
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
        Ok(self.db.query_one(
            "INSERT INTO achievement (game_id, name, description, points) VALUES ($1, $2, $3, $4) RETURNING id",
            &[&game_id, &name, &description, &points],
        )?.get(0))
    }

    fn achievements(&mut self) -> Result<Vec<Achievement>, AppError> {
        Ok(self
            .db
            .query(
                "SELECT id, game_id, name, description, points FROM achievement ORDER BY game_id, id",
                &[],
            )?
            .iter()
            .map(|row| Achievement::from(StoredAchievement::from(row)))
            .collect())
    }

    fn unlock(&mut self, player_id: i64, achievement_id: i64) -> Result<(), AppError> {
        // The player_game foreign key rejects the unlock when the game is not in the player's library.
        let inserted = self.db.execute(
            "INSERT INTO player_achievement (player_id, achievement_id, game_id)
             SELECT $1, id, game_id FROM achievement WHERE id = $2",
            &[&player_id, &achievement_id],
        )?;
        if inserted == 0 {
            return Err("Achievement not found. Use all-items to list IDs.".into());
        }
        Ok(())
    }
}

impl From<postgres::Error> for AppError {
    fn from(error: postgres::Error) -> Self {
        // The driver's Display only says "db error"; the server message names the violated rule.
        // The detail names the offending value, such as the missing genre ID.
        match error.as_db_error() {
            Some(db_error) => match db_error.detail() {
                Some(detail) => Self(format!("{}. {detail}", db_error.message())),
                None => Self(db_error.message().to_owned()),
            },
            // Connection errors keep the cause, such as a refused connection, in their source.
            None => match error.source() {
                Some(source) => Self(format!("{error}: {source}")),
                None => Self(error.to_string()),
            },
        }
    }
}
