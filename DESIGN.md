# Design: Replace MockDB with Diesel and Postgres

## Overview
The application currently uses an in-memory `HashMap` to store data. This needs to be replaced with a persistent PostgreSQL database using the `diesel` ORM.

## Architecture
- **Database:** PostgreSQL
- **ORM:** Diesel
- **Connection Pooling:** `r2d2` for managing database connections.

## Schema
- Define a `users` table (or whatever the entities are) in a Diesel migration.

## Implementation Details
1. Add `diesel` and `r2d2` to `Cargo.toml`.
2. Install the `diesel_cli`.
3. Create database migration files.
4. Replace the `MockDB` trait/implementation with a `PostgresDB` implementation that uses a `diesel` connection pool.
5. Update application logic to use the new DB layer.

