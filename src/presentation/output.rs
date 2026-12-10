use super::models::{Player, PlayerGame, Response};

impl Response {
    pub fn text(self) -> String {
        fn players(players: &[Player]) -> String {
            let mut text = "ID\tUsername\tEmail\n".to_owned();
            for player in players {
                text.push_str(&format!(
                    "{}\t{}\t{}\n",
                    player.id, player.username, player.email
                ));
            }
            text
        }

        fn library_entries(entries: &[PlayerGame]) -> String {
            let mut text = "Player ID\tGame ID\tTitle\tAdded at\n".to_owned();
            for entry in entries {
                text.push_str(&format!(
                    "{}\t{}\t{}\t{}\n",
                    entry.player_id, entry.game_id, entry.title, entry.added_at
                ));
            }
            text
        }

        match self {
            Self::AllItems(items) => {
                let mut text = format!(
                    "Players\n{}\nGames\nID\tTitle\tReleased\tGenres\n",
                    players(&items.players)
                );
                for game in items.games {
                    text.push_str(&format!(
                        "{}\t{}\t{}\t{}\n",
                        game.id, game.title, game.release_date, game.genres
                    ));
                }
                text.push_str("\nGenres\nID\tName\n");
                for genre in items.genres {
                    text.push_str(&format!("{}\t{}\n", genre.id, genre.name));
                }
                text.push_str(&format!(
                    "\nLibrary entries\n{}",
                    library_entries(&items.library)
                ));
                text.push_str("\nAchievements\nID\tGame ID\tName\tDescription\tPoints\n");
                for achievement in items.achievements {
                    text.push_str(&format!(
                        "{}\t{}\t{}\t{}\t{}\n",
                        achievement.id,
                        achievement.game_id,
                        achievement.name,
                        achievement.description,
                        achievement.points
                    ));
                }
                text
            }
            Self::Created(id) => format!("{id}\n"),
            Self::GameAddedToLibrary {
                player_id,
                game_id,
                genre_ids,
                achievement_ids,
            } => format!(
                "Game ID: {game_id}\nAssigned genre IDs: {genre_ids:?}\nCreated achievement IDs: {achievement_ids:?}\nGame added to player {player_id}'s library.\n"
            ),
            Self::GenreAssigned => "Genre assigned.\n".to_owned(),
            Self::AddedToLibrary => "Game added to library.\n".to_owned(),
            Self::Library(library) => {
                let mut text = format!(
                    "Player\n{}\nGames\n",
                    players(std::slice::from_ref(&library.player))
                );
                if library.entries.is_empty() {
                    text.push_str(&library_entries(&[]));
                    text.push_str("No games in this player's library.\n");
                }
                for entry in &library.entries {
                    // Repeat game labels because the achievement table separates consecutive games.
                    text.push_str(&library_entries(std::slice::from_ref(entry)));
                    if entry.achievements.is_empty() {
                        text.push_str("  No achievements for this game.\n");
                    } else {
                        text.push_str("  Achievements\n  ID\tName\tDescription\tPoints\tStatus\n");
                        for item in &entry.achievements {
                            let achievement = &item.achievement;
                            text.push_str(&format!(
                                "  {}\t{}\t{}\t{}\t{}\n",
                                achievement.id,
                                achievement.name,
                                achievement.description,
                                achievement.points,
                                item.status,
                            ));
                        }
                    }
                }
                text
            }
            Self::AchievementUnlocked => "Achievement unlocked.\n".to_owned(),
        }
    }
}
