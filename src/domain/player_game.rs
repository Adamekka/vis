use super::LibraryAchievement;

pub struct PlayerGame {
    pub player_id: i64,
    pub game_id: i64,
    pub title: String,
    pub added_at: String,
    pub achievements: Vec<LibraryAchievement>,
}
