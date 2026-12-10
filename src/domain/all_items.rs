use super::{Achievement, Game, Genre, PlayerGame, PlayerListing};

pub struct AllItems {
    pub players: Vec<PlayerListing>,
    pub games: Vec<Game>,
    pub genres: Vec<Genre>,
    pub library: Vec<PlayerGame>,
    pub achievements: Vec<Achievement>,
}
