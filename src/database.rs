use anyhow::{anyhow, Result};
use bigdecimal::{BigDecimal, Zero};
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};
pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();
use diesel::prelude::*;
use diesel::r2d2::{self, ConnectionManager};

type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

pub struct PostgresDB {
    pool: DbPool,
}

impl PostgresDB {
    pub fn new(database_url: &str) -> Self {
        let manager = ConnectionManager::<PgConnection>::new(database_url);
        let pool = r2d2::Pool::builder()
            .build(manager)
            .expect("Failed to create pool.");
        
        let db = PostgresDB { pool };
        db.run_migrations();
        db
    }

    fn run_migrations(&self) {
        let mut conn = self.pool.get().expect("Failed to get connection for migrations");
        conn.run_pending_migrations(MIGRATIONS)
            .expect("Failed to run migrations");
    }

    pub fn reset(&self) -> Result<()> {
        use crate::schema::accounts::dsl::*;
        let mut conn = self.pool.get()?;
        diesel::delete(accounts).execute(&mut conn)?;
        Ok(())
    }

    pub fn balance(&self, account_id: &str) -> Result<BigDecimal> {
        use crate::schema::accounts::dsl::*;
        let mut conn = self.pool.get()?;
        
        let account_balance = accounts
            .filter(id.eq(account_id))
            .select(balance)
            .first::<BigDecimal>(&mut conn)
            .optional()?
            .ok_or_else(|| anyhow!("Account not found"))?;

        Ok(account_balance)
    }

    pub fn deposit(&self, account_id: &str, amount: BigDecimal) -> Result<BigDecimal> {
        use crate::schema::accounts::dsl::*;
        let mut conn = self.pool.get()?;

        let new_balance = diesel::insert_into(accounts)
            .values((id.eq(account_id), balance.eq(&amount)))
            .on_conflict(id)
            .do_update()
            .set(balance.eq(balance + amount))
            .returning(balance)
            .get_result::<BigDecimal>(&mut conn)?;

        Ok(new_balance)
    }

    pub fn withdraw(&self, account_id: &str, amount: BigDecimal) -> Result<BigDecimal> {
        use crate::schema::accounts::dsl::*;
        let mut conn = self.pool.get()?;

        conn.transaction::<BigDecimal, diesel::result::Error, _>(|conn| {
            let current = accounts
                .filter(id.eq(account_id))
                .select(balance)
                .first::<BigDecimal>(conn)
                .optional()?
                .ok_or(diesel::result::Error::NotFound)?;

            if current < amount {
                return Err(diesel::result::Error::RollbackTransaction);
            }

            let new_balance = diesel::update(accounts.find(account_id))
                .set(balance.eq(balance - amount))
                .returning(balance)
                .get_result::<BigDecimal>(conn)?;

            Ok(new_balance)
        }).map_err(|e| anyhow!("Withdrawal failed: {:?}", e))
    }

    pub fn transfer(&self, origin: &str, destination: &str, amount: BigDecimal) -> Result<()> {
        use crate::schema::accounts::dsl::*;
        let mut conn = self.pool.get()?;

        conn.transaction::<_, diesel::result::Error, _>(|conn| {
            // Withdraw
            let current_origin = accounts
                .filter(id.eq(origin))
                .select(balance)
                .first::<BigDecimal>(conn)
                .optional()?
                .ok_or(diesel::result::Error::NotFound)?;

            if current_origin < amount {
                return Err(diesel::result::Error::RollbackTransaction);
            }

            diesel::update(accounts.find(origin))
                .set(balance.eq(balance - &amount))
                .execute(conn)?;

            // Deposit
            diesel::insert_into(accounts)
                .values((id.eq(destination), balance.eq(&amount)))
                .on_conflict(id)
                .do_update()
                .set(balance.eq(balance + &amount))
                .execute(conn)?;

            Ok(())
        }).map_err(|e| anyhow!("Transfer failed: {:?}", e))
    }
}
