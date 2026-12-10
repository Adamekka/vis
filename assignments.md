# Assignments

## 24.9. Modely

Design the data model for a game library manager and draw it as a diagram in `diagram.drawio`.

- Use about five tables: players own games, and games have achievements.
- Add game genres in a separate table, with a many-to-many relationship between games and genres.
- Implement the model in Rust as simply as possible, with PostgreSQL running in Docker.
- Give each domain entity its own type in its own source file.

## 1.10. Návrh datové vrstvy

Design a data layer that hides how the data is stored, so the database can be swapped for another backend such as file storage.

- Add a file storage backend that keeps the whole library in a single JSON file.
- Create the file automatically when it does not exist.

## 8.10. GetAllItems Use case

Split the application into a presentation layer, a domain layer, and a data layer, then implement a use case that lists all items.

- Give each layer its own models, with explicit mappers between them.
- Add a service layer for the application's operations.

## 15.10. Insert use case

Create a very simple, minimal native GUI that offers every action the command-line interface supports.

## 22.10. Get Order

Load an order from the database and show it. A game library has no orders, so show a player's library instead.

- Load the data either with several queries or, preferably, with a single query that uses several joins.
- Show the achievements of each game in the library, including the ones the player has not unlocked yet.

## 29.10. Insert Order

Build an insert from small, reusable steps.

- Write a more complex use case that shows each insert running as a separate step.
- If a later step fails, keep the inserts that already succeeded.

## 5.11. Configuration File and Unit of Work

Check whether the application uses database transactions and whether it reuses one database connection or opens a new one for each operation. Then add transactions.

## 26.11. Authentication

Implement a simple, naive sign-in that supports several roles.

- Change at least one read operation so it returns different results for different roles.
- Keep a global current user and pass it to the services through dependency injection.
- Check authentication and authorization in both the presentation layer and the domain layer.
