//! Role rules: admins may do everything; players may read and manage only their own library.

use crate::app_error::AppError;

use super::{Action, Email, Operation, Player, PlayerListing, Role, User};

impl User {
    /// Whether the role may use this kind of action at all; player-scoped input is checked by `authorize`.
    pub fn may_use(&self, action: Action) -> bool {
        match self.role {
            Role::Admin => true,
            // Exhaustive so a new action needs an explicit decision for players.
            Role::Player { .. } => match action {
                Action::AllItems | Action::AddToLibrary | Action::Library | Action::Unlock => true,
                Action::AddPlayer
                | Action::AddGame
                | Action::AddGameToLibrary
                | Action::AddGenre
                | Action::TagGame
                | Action::AddAchievement => false,
            },
        }
    }

    pub fn authorize(&self, operation: &Operation) -> Result<(), AppError> {
        let allowed = self.may_use(operation.action())
            && match (self.role, operation) {
                (
                    Role::Player { player_id },
                    Operation::AddToLibrary {
                        player_id: target, ..
                    }
                    | Operation::Library { player_id: target }
                    | Operation::Unlock {
                        player_id: target, ..
                    },
                ) => *target == player_id,
                _ => true,
            };
        if allowed {
            Ok(())
        } else {
            Err("Your account cannot do this. Players can view all items and manage only their own library.".into())
        }
    }

    pub fn view_player(&self, player: Player) -> PlayerListing {
        let visible = match self.role {
            Role::Admin => true,
            Role::Player { player_id } => player_id == player.id,
        };
        PlayerListing {
            id: player.id,
            username: player.username,
            email: if visible {
                Email::Visible(player.email)
            } else {
                Email::Hidden
            },
        }
    }
}
