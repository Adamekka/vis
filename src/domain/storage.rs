use crate::app_error::AppError;

use super::{
    Achievement, Game, GameGenre, Genre, NewAchievement, NewGame, NewGenre, NewPlayer, Player,
    PlayerLibrary,
};

pub trait Storage {
    type Transaction<'a>: Storage
    where
        Self: 'a;

    /// Commit all changes if the operation succeeds; discard them if it fails.
    fn transaction<'a, R>(
        &'a mut self,
        operation: impl FnOnce(&mut Self::Transaction<'a>) -> Result<R, AppError>,
    ) -> Result<R, AppError>;

    fn add_player(&mut self, player: NewPlayer) -> Result<i64, AppError>;
    fn players(&mut self) -> Result<Vec<Player>, AppError>;
    fn add_game(&mut self, game: NewGame) -> Result<i64, AppError>;
    fn games(&mut self) -> Result<Vec<Game>, AppError>;
    fn add_genre(&mut self, genre: NewGenre) -> Result<i64, AppError>;
    fn genres(&mut self) -> Result<Vec<Genre>, AppError>;
    fn tag_game(&mut self, tag: GameGenre) -> Result<(), AppError>;
    fn add_to_library(&mut self, player_id: i64, game_id: i64) -> Result<(), AppError>;
    fn library(&mut self, player_id: i64) -> Result<PlayerLibrary, AppError>;
    fn add_achievement(
        &mut self,
        game_id: i64,
        achievement: NewAchievement,
    ) -> Result<i64, AppError>;
    /// All achievements, ordered by game and then ID.
    fn achievements(&mut self) -> Result<Vec<Achievement>, AppError>;
    /// PostgreSQL rejects the unlock unless the achievement's game is in the player's library.
    fn unlock(&mut self, player_id: i64, achievement_id: i64) -> Result<(), AppError>;
}
