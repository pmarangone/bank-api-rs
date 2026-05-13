use diesel::prelude::*;
use diesel::r2d2::{self, ConnectionManager};
use std::env;

pub type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

pub fn establish_connection_pool() -> DbPool {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    r2d2::Pool::builder()
        .build(manager)
        .expect("Failed to create pool.")
}

use crate::schema::balances;

#[derive(Queryable, Insertable, AsChangeset, Selectable)]
#[diesel(table_name = balances)]
pub struct Balance {
    pub id: String,
    pub balance: f32,
}

pub struct PostgresDB {
    pub pool: DbPool,
}

impl PostgresDB {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    pub fn get_conn(&self) -> Result<r2d2::PooledConnection<ConnectionManager<PgConnection>>, diesel::result::Error> {
        self.pool.get().map_err(|e| diesel::result::Error::DatabaseError(diesel::result::DatabaseErrorKind::Unknown, Box::new(e.to_string())))
    }

    pub fn balance(&self, account_id: &str) -> Result<f32, anyhow::Error> {
        use crate::schema::balances::dsl::*;
        let mut conn = self.get_conn()?;
        let b = balances.filter(id.eq(account_id))
            .select(balance)
            .first::<f32>(&mut conn)
            .optional()?
            .ok_or_else(|| anyhow::anyhow!("does not contain key"))?;
        Ok(b)
    }

    pub fn deposit(&self, account_id: &str, amount: f32) -> Result<f32, anyhow::Error> {
        use crate::schema::balances::dsl::*;
        let mut conn = self.get_conn()?;

        let new_balance = diesel::insert_into(balances)
            .values((id.eq(account_id), balance.eq(amount)))
            .on_conflict(id)
            .do_update()
            .set(balance.eq(balance + amount))
            .returning(balance)
            .get_result::<f32>(&mut conn)?;
        
        Ok(new_balance)
    }

    pub fn withdraw(&self, account_id: &str, amount: f32) -> Result<f32, anyhow::Error> {
        use crate::schema::balances::dsl::*;
        let mut conn = self.get_conn()?;

        let current = self.balance(account_id)?;
        if current < amount {
            return Err(anyhow::anyhow!("amount is greater than current balance"));
        }

        let new_balance = diesel::update(balances.find(account_id))
            .set(balance.eq(balance - amount))
            .returning(balance)
            .get_result::<f32>(&mut conn)?;
        
        Ok(new_balance)
    }
    
    pub fn reset(&self) -> Result<(), anyhow::Error> {
        use crate::schema::balances::dsl::*;
        let mut conn = self.get_conn()?;
        diesel::delete(balances).execute(&mut conn)?;
        Ok(())
    }

    pub fn transfer(&self, origin: &str, destination: &str, amount: f32) -> Result<bool, anyhow::Error> {
        let mut conn = self.get_conn()?;
        conn.transaction::<bool, anyhow::Error, _>(|conn| {
            // Need to implement manually with conn passed to helper methods
            // Or just inline them for the transaction
            use crate::schema::balances::dsl::*;
            
            let source_balance = balances.filter(id.eq(origin))
                .select(balance)
                .first::<f32>(conn)
                .optional()?
                .ok_or_else(|| anyhow::anyhow!("origin does not exist"))?;
            
            if source_balance < amount {
                return Err(anyhow::anyhow!("amount is greater than current balance"));
            }
            
            diesel::update(balances.find(origin))
                .set(balance.eq(balance - amount))
                .execute(conn)?;
                
            diesel::insert_into(balances)
                .values((id.eq(destination), balance.eq(amount)))
                .on_conflict(id)
                .do_update()
                .set(balance.eq(balance + amount))
                .execute(conn)?;
                
            Ok(true)
        })
    }
}
