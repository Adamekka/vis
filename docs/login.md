# Sign-in and roles

The app uses a deliberately naive login: a fixed list of demo accounts with plaintext passwords.

| Username | Password | Role |
| --- | --- | --- |
| `admin` | `admin` | Admin |
| `alex` | `alex` | Player 1 |
| `sam` | `sam` | Player 2 |

Commands sign in with `--user` and `--password`, for example `vis --user alex --password alex all-items`. The window shows a sign-in form first and a **Sign out** button afterwards.

## Rules

- Admins can run every action.
- Players can run `all-items`, which lists every player's library entries. `library`, `add-to-library`, and `unlock` work only for their own player ID. They cannot add players, games, genres, or achievements, assign genres, or run `add-game-to-library`.
- The players section of `all-items` shows every email to admins. Players see only their own email; other emails show as `(hidden)`.

## Where the checks live

- **Presentation** requires a signed-in user before any action runs. The window lists only the actions the signed-in role may use.
- **Domain** verifies credentials and authorizes every operation, including the player-ownership check. It also decides which player emails are visible.
- **Service** receives the app-wide current user through its constructor. `main` creates one shared `CurrentUser` and injects it, so sign-in and sign-out are visible to every holder.
