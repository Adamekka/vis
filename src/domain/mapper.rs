//! Fallible mappings validate raw input before constructing domain write models.

use crate::app_error::AppError;

use super::{NewAchievement, NewGame, NewGenre, NewPlayer};

const BLANK: &str = "Names, email, and descriptions must not be blank.";

impl TryFrom<(String, String)> for NewPlayer {
    type Error = AppError;

    fn try_from((username, email): (String, String)) -> Result<Self, Self::Error> {
        if username.trim().is_empty() || email.trim().is_empty() {
            return Err(BLANK.into());
        }
        Ok(Self { username, email })
    }
}

impl TryFrom<(String, String)> for NewGame {
    type Error = AppError;

    fn try_from((title, release_date): (String, String)) -> Result<Self, Self::Error> {
        if title.trim().is_empty() {
            return Err(BLANK.into());
        }
        let date = chrono::NaiveDate::parse_from_str(&release_date, "%Y-%m-%d").map_err(|_| {
            AppError::from("Invalid release date. Use a valid date in YYYY-MM-DD format.")
        })?;
        Ok(Self {
            title,
            // Chrono accepts short years such as "01-02-03", which PostgreSQL would read as
            // 2003-01-02; storing the parsed date with a four-digit year keeps them consistent.
            release_date: date.format("%Y-%m-%d").to_string(),
        })
    }
}

impl TryFrom<String> for NewGenre {
    type Error = AppError;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        if name.trim().is_empty() {
            return Err(BLANK.into());
        }
        Ok(Self { name })
    }
}

impl TryFrom<(String, String, i32)> for NewAchievement {
    type Error = AppError;

    fn try_from((name, description, points): (String, String, i32)) -> Result<Self, Self::Error> {
        if name.trim().is_empty() || description.trim().is_empty() {
            return Err(BLANK.into());
        }
        if points < 0 {
            return Err("Points must be zero or greater.".into());
        }
        Ok(Self {
            name,
            description,
            points,
        })
    }
}
