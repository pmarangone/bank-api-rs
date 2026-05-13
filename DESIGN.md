# Design: Replace MockDB with diesel-rs and Postgres

## Goal
Replace the current in-memory `HashMap` database implementation with a persistent PostgreSQL database using the `diesel` ORM.

## Plan
1. Add `diesel` and `dotenv` dependencies to `Cargo.toml`.
2. Configure database connection via environment variables.
3. Define Diesel schema and model structs.
4. Update the repository layer to use `diesel` connection pools for database operations.
5. Create migration files to define the database schema.
6. Refactor existing services to use the new repository implementation.

