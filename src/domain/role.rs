#[derive(Clone, Copy)]
pub enum Role {
    Admin,
    Player { player_id: i64 },
}
