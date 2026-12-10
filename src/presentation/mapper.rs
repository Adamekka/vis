//! Maps CLI commands to service requests and service results to display models.

use crate::{
    app_error::AppError,
    service::models::{self as service, Request},
};

use super::{command::Command, models};

impl TryFrom<Command> for Request {
    type Error = AppError;

    fn try_from(command: Command) -> Result<Self, Self::Error> {
        Ok(match command {
            Command::AllItems => Request::AllItems,
            Command::AddPlayer { username, email } => Request::AddPlayer { username, email },
            Command::AddGame {
                title,
                release_date,
            } => Request::AddGame {
                title,
                release_date,
            },
            Command::AddGameToLibrary {
                player_id,
                title,
                release_date,
                genre_ids,
                achievements,
            } => {
                let (entries, remainder) = achievements.as_chunks::<3>();
                assert!(
                    remainder.is_empty(),
                    "clap groups achievement fields in threes"
                );
                let achievements = entries
                    .iter()
                    .map(|[name, description, points]| {
                        Ok(service::NewAchievement {
                            name: name.clone(),
                            description: description.clone(),
                            points: points.parse().map_err(|error| {
                                AppError(format!("Invalid achievement points: {error}"))
                            })?,
                        })
                    })
                    .collect::<Result<_, AppError>>()?;
                Request::AddGameToLibrary {
                    player_id,
                    title,
                    release_date,
                    genre_ids,
                    achievements,
                }
            }
            Command::AddGenre { name } => Request::AddGenre { name },
            Command::TagGame { game_id, genre_id } => Request::TagGame { game_id, genre_id },
            Command::AddToLibrary { player_id, game_id } => {
                Request::AddToLibrary { player_id, game_id }
            }
            Command::Library { player_id } => Request::Library { player_id },
            Command::AddAchievement {
                game_id,
                name,
                description,
                points,
            } => Request::AddAchievement {
                game_id,
                name,
                description,
                points,
            },
            Command::Unlock {
                player_id,
                achievement_id,
            } => Request::Unlock {
                player_id,
                achievement_id,
            },
        })
    }
}

impl From<service::PlayerListing> for models::Player {
    fn from(value: service::PlayerListing) -> Self {
        Self {
            id: value.id,
            username: value.username,
            email: match value.email {
                service::Email::Visible(email) => email,
                service::Email::Hidden => "(hidden)".to_owned(),
            },
        }
    }
}

impl From<service::User> for models::User {
    fn from(value: service::User) -> Self {
        Self {
            username: value.username,
            role: match value.role {
                service::Role::Admin => "Admin".to_owned(),
                service::Role::Player { player_id } => format!("Player {player_id}"),
            },
            // Names must match the clap subcommand names, which clap derives from the Command variants.
            actions: value
                .actions
                .into_iter()
                .map(|action| match action {
                    service::Action::AllItems => "all-items",
                    service::Action::AddPlayer => "add-player",
                    service::Action::AddGame => "add-game",
                    service::Action::AddGameToLibrary => "add-game-to-library",
                    service::Action::AddGenre => "add-genre",
                    service::Action::TagGame => "tag-game",
                    service::Action::AddToLibrary => "add-to-library",
                    service::Action::Library => "library",
                    service::Action::AddAchievement => "add-achievement",
                    service::Action::Unlock => "unlock",
                })
                .collect(),
        }
    }
}

impl From<service::Player> for models::Player {
    fn from(value: service::Player) -> Self {
        Self {
            id: value.id,
            username: value.username,
            email: value.email,
        }
    }
}

impl From<service::Game> for models::Game {
    fn from(value: service::Game) -> Self {
        Self {
            id: value.id,
            title: value.title,
            release_date: value.release_date,
            genres: value.genres.join(", "),
        }
    }
}

impl From<service::Genre> for models::Genre {
    fn from(value: service::Genre) -> Self {
        Self {
            id: value.id,
            name: value.name,
        }
    }
}

impl From<service::PlayerGame> for models::PlayerGame {
    fn from(value: service::PlayerGame) -> Self {
        Self {
            player_id: value.player_id,
            game_id: value.game_id,
            title: value.title,
            added_at: value.added_at,
            achievements: value.achievements.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<service::LibraryAchievement> for models::LibraryAchievement {
    fn from(value: service::LibraryAchievement) -> Self {
        Self {
            achievement: value.achievement.into(),
            status: if value.unlocked { "Unlocked" } else { "Locked" },
        }
    }
}

impl From<service::PlayerLibrary> for models::PlayerLibrary {
    fn from(value: service::PlayerLibrary) -> Self {
        Self {
            player: value.player.into(),
            entries: value.entries.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<service::Achievement> for models::Achievement {
    fn from(value: service::Achievement) -> Self {
        Self {
            id: value.id,
            game_id: value.game_id,
            name: value.name,
            description: value.description,
            points: value.points,
        }
    }
}

impl From<service::AllItems> for models::AllItems {
    fn from(value: service::AllItems) -> Self {
        Self {
            players: value.players.into_iter().map(Into::into).collect(),
            games: value.games.into_iter().map(Into::into).collect(),
            genres: value.genres.into_iter().map(Into::into).collect(),
            library: value.library.into_iter().map(Into::into).collect(),
            achievements: value.achievements.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<service::Response> for models::Response {
    fn from(response: service::Response) -> Self {
        match response {
            service::Response::AllItems(value) => Self::AllItems(value.into()),
            service::Response::Created(value) => Self::Created(value),
            service::Response::GameAddedToLibrary {
                player_id,
                game_id,
                genre_ids,
                achievement_ids,
            } => Self::GameAddedToLibrary {
                player_id,
                game_id,
                genre_ids,
                achievement_ids,
            },
            service::Response::GenreAssigned => Self::GenreAssigned,
            service::Response::AddedToLibrary => Self::AddedToLibrary,
            service::Response::Library(value) => Self::Library(value.into()),
            service::Response::AchievementUnlocked => Self::AchievementUnlocked,
        }
    }
}
