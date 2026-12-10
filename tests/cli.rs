use std::{env, fs, panic, process::Command, time::SystemTime};

use postgres::{Client, NoTls, error::SqlState};

#[test]
fn help_and_configuration_errors() {
    let help = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("--help")
        .env_remove("DATABASE_URL")
        .output()
        .unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("add-game-to-library"));

    let output = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("all-items")
        .env_remove("DATABASE_URL")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Set DATABASE_URL"));

    let failure = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("all-items")
        .env("DATABASE_URL", "invalid-connection-string")
        .output()
        .unwrap();
    assert!(!failure.status.success());
    assert!(String::from_utf8_lossy(&failure.stderr).contains("Could not connect to PostgreSQL"));
}

#[test]
#[ignore = "requires TEST_DATABASE_URL pointing to a running PostgreSQL database"]
fn postgres_workflow() {
    let database_url = env::var("TEST_DATABASE_URL").expect("Set TEST_DATABASE_URL explicitly");
    assert!(!database_url.trim().is_empty());
    let config: postgres::Config = database_url.parse().unwrap();
    assert!(
        config.get_options().is_none(),
        "Test sets its own search_path; omit connection options"
    );
    let mut admin = config.connect(NoTls).unwrap();
    let nonce = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let schema = format!("vis_test_{}_{nonce}", std::process::id());
    admin
        .batch_execute(&format!("CREATE SCHEMA {schema}"))
        .unwrap();
    // Each CLI process shares only this test's schema, leaving existing application data untouched.
    let scoped_url =
        if database_url.starts_with("postgres://") || database_url.starts_with("postgresql://") {
            let separator = if database_url.contains('?') { '&' } else { '?' };
            format!("{database_url}{separator}options=-csearch_path%3D{schema}")
        } else {
            format!("{database_url} options='-csearch_path={schema}'")
        };

    // Clean up the private schema even if a workflow assertion fails.
    let result = panic::catch_unwind(|| {
        let mut db = Client::connect(&scoped_url, NoTls).unwrap();
        db.batch_execute(include_str!("../schema.sql")).unwrap();
        let table_count: i64 = db.query_one(
            "SELECT count(*) FROM information_schema.tables WHERE table_schema = current_schema()",
            &[],
        ).unwrap().get(0);
        assert_eq!(table_count, 7);

        let run = |args: &[&str], success: bool| {
            let output = Command::new(env!("CARGO_BIN_EXE_vis"))
                .args(["--user", "admin", "--password", "admin"])
                .args(args)
                .env("DATABASE_URL", &scoped_url)
                .output()
                .unwrap();
            let stdout = String::from_utf8(output.stdout).unwrap();
            let stderr = String::from_utf8(output.stderr).unwrap();
            assert_eq!(
                output.status.success(),
                success,
                "{args:?}\n{stdout}\n{stderr}"
            );
            if success {
                // Preserve trailing tabs because they represent empty final columns.
                stdout.trim_end_matches('\n').to_owned()
            } else {
                stderr
            }
        };

        let Created {
            player,
            game,
            genre,
            achievement,
            other_achievement,
        } = exercise_workflow(run);

        // Only PostgreSQL enforces uniqueness and relationships.
        for args in [
            &["add-player", "alex", "other@example.test"][..],
            &["add-genre", "Adventure"],
            &["tag-game", &game, &genre],
            &["tag-game", &game, "999999"],
            &["add-achievement", &game, "First step", "Same name", "10"],
            &["add-to-library", &player, &game],
            &["add-to-library", &player, "999999"],
            &["unlock", &player, &achievement],
            &["unlock", &player, &other_achievement],
            &["unlock", &player, "999999"],
        ] {
            run(args, false);
        }

        // The final library insert fails, so the game, genres, and achievements roll back.
        let before = run(&["all-items"], true);
        run(
            &[
                "add-game-to-library",
                "999999",
                "Rejected game",
                "2024-02-29",
                "--genre",
                &genre,
                "--achievement",
                "First step",
                "Finish the tutorial",
                "10",
            ],
            false,
        );
        assert_eq!(run(&["all-items"], true), before);

        // Bypassing the app must not allow mismatched games or negative points.
        let error = db.execute(
            "INSERT INTO player_achievement (player_id, achievement_id, game_id) VALUES ($1, $2, $3)",
            &[
                &player.parse::<i64>().unwrap(),
                &other_achievement.parse::<i64>().unwrap(),
                &game.parse::<i64>().unwrap(),
            ],
        ).unwrap_err();
        assert_eq!(error.code(), Some(&SqlState::FOREIGN_KEY_VIOLATION));
        assert_eq!(
            db.execute("UPDATE achievement SET points = -1", &[])
                .unwrap_err()
                .code(),
            Some(&SqlState::CHECK_VIOLATION)
        );
    });
    admin
        .batch_execute(&format!("DROP SCHEMA {schema} CASCADE"))
        .unwrap();
    if let Err(payload) = result {
        panic::resume_unwind(payload);
    }
}

/// IDs created by the shared workflow, for the backend-specific checks that follow it.
struct Created {
    player: String,
    game: String,
    genre: String,
    achievement: String,
    other_achievement: String,
}

fn exercise_workflow(run: impl Fn(&[&str], bool) -> String) -> Created {
    assert_eq!(
        run(&["all-items"], true),
        concat!(
            "Players\nID\tUsername\tEmail\n\n",
            "Games\nID\tTitle\tReleased\tGenres\n\n",
            "Genres\nID\tName\n\n",
            "Library entries\nPlayer ID\tGame ID\tTitle\tAdded at\n\n",
            "Achievements\nID\tGame ID\tName\tDescription\tPoints",
        )
    );
    let player = run(&["add-player", "alex", "alex@example.test"], true);
    let other_player = run(&["add-player", "sam", "sam@example.test"], true);
    assert_eq!(
        run(&["library", &player], true),
        format!(
            "Player\nID\tUsername\tEmail\n{player}\talex\talex@example.test\n\nGames\nPlayer ID\tGame ID\tTitle\tAdded at\nNo games in this player's library."
        )
    );
    assert!(run(&["add-player", "   ", "blank@example.test"], false).contains("must not be blank"));
    assert!(run(&["library", "999999"], false).contains("Player not found"));

    // Quotes and SQL-like text must remain data in parameterized statements.
    let title = "Player's game'; DROP TABLE game; --";
    let game = run(&["add-game", title, "2020-01-02"], true);
    let other_game = run(&["add-game", "Another game", "2021-02-03"], true);
    assert!(
        run(&["add-game", "Invalid date", "2025-02-30"], false).contains("Invalid release date")
    );
    // Short years are stored as the parsed date, not reinterpreted by the database.
    run(&["add-game", "Short year", "01-02-03"], true);
    assert!(run(&["all-items"], true).contains("Short year\t0001-02-03"));
    let genre = run(&["add-genre", "Adventure"], true);
    let other_genre = run(&["add-genre", "Puzzle"], true);
    run(&["tag-game", &game, &genre], true);
    run(&["tag-game", &game, &other_genre], true);

    let achievement = run(
        &[
            "add-achievement",
            &game,
            "First step",
            "Finish the tutorial",
            "10",
        ],
        true,
    );
    let other_achievement = run(
        &[
            "add-achievement",
            &other_game,
            "First step",
            "Finish the game",
            "20",
        ],
        true,
    );
    let locked_achievement = run(
        &[
            "add-achievement",
            &game,
            "Explorer",
            "Visit every area",
            "25",
        ],
        true,
    );
    assert!(
        run(
            &["add-achievement", &game, "Invalid", "Negative points", "-1",],
            false,
        )
        .contains("Points must be zero or greater")
    );

    run(&["add-to-library", &player, &game], true);
    run(&["add-to-library", &other_player, &game], true);
    run(&["unlock", &player, &achievement], true);
    let library = run(&["library", &player], true);
    assert!(library.contains(&format!("{player}\t{game}\t{title}\t")));
    assert!(library.contains(&format!(
        "  {achievement}\tFirst step\tFinish the tutorial\t10\tUnlocked"
    )));
    assert!(library.contains(&format!(
        "  {locked_achievement}\tExplorer\tVisit every area\t25\tLocked"
    )));
    assert!(!library.contains("Finish the game"));
    assert!(run(&["library", &other_player], true).contains(&format!(
        "  {achievement}\tFirst step\tFinish the tutorial\t10\tLocked"
    )));

    run(&["add-game", "Untagged game", "2023-04-05"], true);
    let all_items = run(&["all-items"], true);
    let sections: Vec<_> = all_items.split("\n\n").collect();
    assert_eq!(sections.len(), 5);
    assert!(sections[0].contains("sam\tsam@example.test"));
    assert!(sections[1].contains(&format!("{title}\t2020-01-02\tAdventure, Puzzle")));
    assert!(sections[1].contains("Untagged game\t2023-04-05\t"));
    assert!(sections[2].contains(&format!("{other_genre}\tPuzzle")));
    assert_eq!(sections[3].lines().count(), 4);
    assert!(sections[4].contains("Visit every area\t25"));

    let setup = run(
        &[
            "add-game-to-library",
            &player,
            "Complete game",
            "2024-02-29",
            "--genre",
            &genre,
            "--genre",
            &other_genre,
            "--achievement",
            "First step",
            "Finish the tutorial",
            "10",
            "--achievement",
            "Explorer",
            "Visit every area",
            "25",
        ],
        true,
    );
    assert!(setup.contains(&format!("Assigned genre IDs: [{genre}, {other_genre}]")));
    assert!(setup.contains(&format!("Game added to player {player}'s library.")));
    // Composite achievements arrive as text, so only the domain rejects negative points here.
    assert!(
        run(
            &[
                "add-game-to-library",
                &player,
                "Negative game",
                "2024-02-29",
                "--genre",
                &genre,
                "--achievement",
                "First step",
                "Finish the tutorial",
                "-1",
            ],
            false,
        )
        .contains("Points must be zero or greater")
    );
    let setup_game = setup
        .lines()
        .next()
        .unwrap()
        .strip_prefix("Game ID: ")
        .unwrap();
    assert!(run(&["all-items"], true).contains(&format!(
        "{setup_game}\tComplete game\t2024-02-29\tAdventure, Puzzle"
    )));
    let library = run(&["library", &player], true);
    assert!(library.contains(&format!("{player}\t{setup_game}\tComplete game\t")));
    // The first game already has an Explorer achievement, so the new game adds a second one.
    assert_eq!(
        library
            .matches("Explorer\tVisit every area\t25\tLocked")
            .count(),
        2
    );
    Created {
        player,
        game,
        genre,
        achievement,
        other_achievement,
    }
}

#[test]
fn json_workflow() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("library.json");
    let run = |args: &[&str], success: bool| {
        let before = if path.exists() {
            Some(fs::read(&path).unwrap())
        } else {
            None
        };
        let output = Command::new(env!("CARGO_BIN_EXE_vis"))
            .arg("--json")
            .arg(&path)
            .args(["--user", "admin", "--password", "admin"])
            .args(args)
            .env_remove("DATABASE_URL")
            .output()
            .unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(
            output.status.success(),
            success,
            "{args:?}\n{stdout}\n{stderr}"
        );
        if success {
            if (args == ["all-items"] || args[0] == "library")
                && let Some(before) = before
            {
                assert_eq!(
                    fs::read(&path).unwrap(),
                    before,
                    "Listing data changed the library"
                );
            }
            // Preserve trailing tabs because they represent empty final columns.
            stdout.trim_end_matches('\n').to_owned()
        } else {
            assert_eq!(
                fs::read(&path).unwrap(),
                before.unwrap(),
                "A rejected command changed the library"
            );
            stderr
        }
    };
    let Created { player, game, .. } = exercise_workflow(run);

    // JSON writes are unchecked, so dangling IDs are stored and skipped when listing.
    let all_items = run(&["all-items"], true);
    let library = run(&["library", &player], true);
    run(&["tag-game", &game, "999999"], true);
    run(&["add-to-library", &player, "999999"], true);
    run(
        &["add-achievement", "999999", "Orphan", "Missing game", "1"],
        true,
    );
    assert_eq!(run(&["all-items"], true), all_items);
    assert_eq!(run(&["library", &player], true), library);
}

#[test]
fn json_sign_in_and_roles() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("library.json");
    let run = |credentials: &[&str], args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_vis"))
            .arg("--json")
            .arg(&path)
            .args(credentials)
            .args(args)
            .env_remove("DATABASE_URL")
            .output()
            .unwrap();
        let text = if output.status.success() {
            output.stdout
        } else {
            output.stderr
        };
        (output.status.success(), String::from_utf8(text).unwrap())
    };
    let admin = ["--user", "admin", "--password", "admin"];
    let alex = ["--user", "alex", "--password", "alex"];

    let (success, error) = run(&[], &["all-items"]);
    assert!(!success && error.contains("Sign in with --user and --password"));
    let (success, error) = run(&["--user", "admin", "--password", "wrong"], &["all-items"]);
    assert!(!success && error.contains("Incorrect username or password"));

    assert!(run(&admin, &["add-player", "alex", "alex@example.test"]).0);
    assert!(run(&admin, &["add-player", "sam", "sam@example.test"]).0);
    let (_, players) = run(&admin, &["all-items"]);
    assert!(players.contains("sam\tsam@example.test"));

    let (success, players) = run(&alex, &["all-items"]);
    assert!(success);
    assert!(players.contains("alex\talex@example.test"));
    assert!(players.contains("sam\t(hidden)"));

    // Every command is checked for the player role; admin runs all of them in the workflow tests.
    assert!(run(&admin, &["add-game", "Game", "2024-02-29"]).0);
    assert!(
        run(
            &admin,
            &["add-achievement", "1", "First step", "Finish", "10"]
        )
        .0
    );
    for args in [
        &["add-to-library", "1", "1"][..],
        &["library", "1"],
        &["unlock", "1", "1"],
    ] {
        assert!(run(&alex, args).0, "{args:?}");
    }
    for args in [
        &["library", "2"][..],
        &["add-to-library", "2", "1"],
        &["unlock", "2", "1"],
        &["add-player", "lee", "lee@example.test"],
        &["add-game", "Game", "2024-02-29"],
        &["add-genre", "Puzzle"],
        &["tag-game", "1", "1"],
        &["add-achievement", "1", "Explorer", "Visit", "25"],
        &[
            "add-game-to-library",
            "1",
            "Game",
            "2024-02-29",
            "--genre",
            "1",
            "--achievement",
            "Explorer",
            "Visit",
            "25",
        ],
    ] {
        let (success, error) = run(&alex, args);
        assert!(
            !success && error.contains("Your account cannot do this"),
            "{args:?}"
        );
    }
}

#[test]
fn invalid_json_is_not_overwritten() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("library.json");
    fs::write(&path, "{invalid json").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_vis"))
        .arg("--json")
        .arg(&path)
        .arg("all-items")
        .env_remove("DATABASE_URL")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Invalid JSON library"));
    assert_eq!(fs::read_to_string(path).unwrap(), "{invalid json");
}
