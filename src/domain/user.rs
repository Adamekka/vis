use super::Role;

#[derive(Clone)]
pub struct User {
    pub username: String,
    pub role: Role,
}
