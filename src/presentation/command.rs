use clap::Subcommand;

use crate::{app_error::AppError, service::Service};

use super::models::Response;

#[derive(Subcommand)]
pub enum Command {
    /// List all players, games, genres, library entries, and achievements
    AllItems,
    /// Add a player and print their ID
    AddPlayer { username: String, email: String },
    /// Add a game and print its ID; release date uses YYYY-MM-DD
    AddGame { title: String, release_date: String },
    /// Create a game, assign genres, create achievements, and add it to a player's library
    AddGameToLibrary {
        player_id: i64,
        title: String,
        release_date: String,
        #[arg(
            long = "genre",
            required = true,
            value_name = "ID",
            allow_negative_numbers = true
        )]
        genre_ids: Vec<i64>,
        #[arg(long = "achievement", required = true, num_args = 3,
            value_names = ["NAME", "DESCRIPTION", "POINTS"], allow_hyphen_values = true)]
        achievements: Vec<String>,
    },
    /// Add a genre and print its ID
    AddGenre { name: String },
    /// Assign a genre to a game; a game can have multiple genres
    TagGame { game_id: i64, genre_id: i64 },
    /// Add a game to a player's library
    AddToLibrary { player_id: i64, game_id: i64 },
    /// Show a player's details, games, and locked or unlocked achievements
    Library { player_id: i64 },
    /// Add an achievement to a game and print its ID
    AddAchievement {
        game_id: i64,
        name: String,
        description: String,
        // Let "-1" reach the domain's points rule instead of being read as an option.
        #[arg(allow_negative_numbers = true)]
        points: i32,
    },
    /// Unlock an achievement for a player who owns its game
    Unlock { player_id: i64, achievement_id: i64 },
}

impl Command {
    pub fn execute(self, service: &mut impl Service) -> Result<(), AppError> {
        print!(
            "{}",
            Response::from(service.execute(self.try_into()?)?).text()
        );
        Ok(())
    }
}
