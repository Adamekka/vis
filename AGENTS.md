# Game library manager

- This is a school project that will never run in production. Favor small, easy-to-explain implementations and keep verification proportional to the assignment's scope.
- Skip defensive handling: use assertions for invariants and one generic error type carrying a message for user-facing failures. This intentionally overrides the global preference for explicit modeled failures.
- Put all tests in `tests/` and exercise the `vis` binary; do not add test modules to source files.
- Keep this project a small synchronous Rust application with a command-line interface and a minimal native GUI covering the same operations. Use plain SQL for the PostgreSQL backend and Docker Compose for local database setup. Avoid an ORM, server framework, or async application runtime unless requirements justify one.
- Keep the GUI to an action selector, labeled inputs, and results. Reuse the existing service operations and validation.
- Keep presentation, domain, and data responsibilities separated. Domain logic must stay independent of command-line and persistence frameworks.
- The assignment requires models and explicit mappers in each layer, plus an explicit service layer for application operations.
- Model game genres as a many-to-many relationship. Track library entries and achievement unlocks per player.
- PostgreSQL enforces data relationships and uniqueness through its schema constraints, including that an unlocked achievement belongs to a game in the player's library. Preserve those constraints.
- Give each domain entity its own Rust type and source file. Keep command dispatch separate from persistence, with storage operations behind a backend-independent interface. Avoid additional repository layers without a concrete need.

## File storage

- Support a single JSON file as an alternative to PostgreSQL. Create an empty library automatically when the selected file does not exist; fail without overwriting a file that is not valid JSON.
- Keep JSON storage to basic sequential file loading and saving with no relationship, uniqueness, or reference checks; listings skip records whose referenced game or genre is missing. Do not add locking, file versioning, or filesystem edge-case infrastructure unless requested.
