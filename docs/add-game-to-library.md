# Adding a game to a library

`add-game-to-library` creates a new game, assigns existing genres, creates achievements, and adds the game to an existing player's library. Supply at least one genre and one achievement. Repeat `--genre` and `--achievement` to add more. Each achievement takes a name, description, and points.

After creating a player and genres with the standalone commands, use their IDs:

```sh
cargo run -- --user admin --password admin add-game-to-library 1 "New adventure" 2024-02-29 \
  --genre 1 --genre 2 \
  --achievement "First step" "Finish the tutorial" 10 \
  --achievement "Explorer" "Visit every area" 25
```

For JSON storage, put `--json /path/to/library.json` before the command. Without `--json`, the app uses PostgreSQL through `DATABASE_URL`.

In the native GUI, select **Add game to library**, enter the player ID, title, and release date, then fill in the genre and achievement rows. Use **Add genre**, **Add achievement**, and **Remove** to edit the lists. **Run** is enabled when all fields are filled and both lists contain at least one row. Success displays the created game and achievement IDs and the assigned genre IDs.

## Shared operations

The service validates the title, date, and achievement values before writing. It then calls the same storage operations as the standalone commands, in order, inside one storage transaction:

1. `add_game` creates the game and returns its ID (`add-game`).
2. `tag_game` assigns each supplied genre to that ID (`tag-game`).
3. `add_achievement` creates each achievement for that ID (`add-achievement`).
4. `add_to_library` adds the game to the player's library (`add-to-library`).

PostgreSQL uses a transaction on the existing connection and reuses the same SQL statements and constraints. JSON applies the changes to an in-memory copy and saves the complete file once at the end.

## Failure behavior

On PostgreSQL, the workflow is all-or-nothing. It stops on the first failed step and discards all changes made by the command. Existing players, games, genre assignments, achievements, and library entries stay unchanged. Success is reported only after the transaction commits.

For example, if the second achievement repeats the first one's name, the new game, genre assignments, and first achievement are all discarded, and the command shows the database error. A missing player fails at the final step and also discards the earlier changes. JSON storage performs no constraint checks, so these inputs succeed there.

Correct the input and run the complete command again. PostgreSQL may leave gaps in generated IDs after a rollback because sequences are not rolled back.

To demonstrate rollback on PostgreSQL, repeat an achievement name in the command above, then inspect `all-items`. No part of the rejected game setup should appear.
