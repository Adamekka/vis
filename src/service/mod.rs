mod mapper;
pub mod models;

use crate::{
    app_error::AppError,
    domain::{AllItems, CurrentUser, GameGenre, Operation, Outcome, Storage, User, authenticate},
};
use models::{Request, Response};

pub trait Service {
    fn sign_in(&mut self, username: &str, password: &str) -> Result<models::User, AppError>;
    fn sign_out(&mut self);
    fn execute(&mut self, request: Request) -> Result<Response, AppError>;
}

pub struct LibraryService<S> {
    storage: S,
    current_user: CurrentUser,
}

impl<S: Storage> LibraryService<S> {
    pub fn new(storage: S, current_user: CurrentUser) -> Self {
        Self {
            storage,
            current_user,
        }
    }

    fn execute_operation(
        &mut self,
        user: &User,
        operation: Operation,
    ) -> Result<Outcome, AppError> {
        let storage = &mut self.storage;
        let outcome = match operation {
            // Composes the same storage steps as the standalone commands in one transaction.
            Operation::AddGameToLibrary {
                player_id,
                game,
                genre_ids,
                achievements,
            } => storage.transaction(|storage| {
                let game_id = storage.add_game(game)?;
                for &genre_id in &genre_ids {
                    storage.tag_game(GameGenre { game_id, genre_id })?;
                }
                let achievement_ids = achievements
                    .into_iter()
                    .map(|achievement| storage.add_achievement(game_id, achievement))
                    .collect::<Result<_, _>>()?;
                storage.add_to_library(player_id, game_id)?;
                Ok(Outcome::GameAddedToLibrary {
                    player_id,
                    game_id,
                    genre_ids,
                    achievement_ids,
                })
            })?,
            Operation::AllItems => {
                let players = storage.players()?;
                let mut library = Vec::new();
                for player in &players {
                    library.extend(storage.library(player.id)?.entries);
                }
                Outcome::AllItems(AllItems {
                    players: players
                        .into_iter()
                        .map(|player| user.view_player(player))
                        .collect(),
                    games: storage.games()?,
                    genres: storage.genres()?,
                    library,
                    achievements: storage.achievements()?,
                })
            }
            Operation::AddPlayer(player) => Outcome::Created(storage.add_player(player)?),
            Operation::AddGame(game) => Outcome::Created(storage.add_game(game)?),
            Operation::AddGenre(genre) => Outcome::Created(storage.add_genre(genre)?),
            Operation::TagGame(tag) => {
                storage.tag_game(tag)?;
                Outcome::GenreAssigned
            }
            Operation::AddToLibrary { player_id, game_id } => {
                storage.add_to_library(player_id, game_id)?;
                Outcome::AddedToLibrary
            }
            Operation::Library { player_id } => Outcome::Library(storage.library(player_id)?),
            Operation::AddAchievement {
                game_id,
                achievement,
            } => Outcome::Created(storage.add_achievement(game_id, achievement)?),
            Operation::Unlock {
                player_id,
                achievement_id,
            } => {
                storage.unlock(player_id, achievement_id)?;
                Outcome::AchievementUnlocked
            }
        };
        Ok(outcome)
    }
}

impl<S: Storage> Service for LibraryService<S> {
    fn sign_in(&mut self, username: &str, password: &str) -> Result<models::User, AppError> {
        let user = authenticate(username, password)?;
        self.current_user.sign_in(user.clone());
        Ok(user.into())
    }

    fn sign_out(&mut self) {
        self.current_user.sign_out();
    }

    fn execute(&mut self, request: Request) -> Result<Response, AppError> {
        let user = self.current_user.user()?;
        let operation = Operation::try_from(request)?;
        user.authorize(&operation)?;
        self.execute_operation(&user, operation).map(Into::into)
    }
}
