use dashmap::DashMap;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{Pool, Sqlite};
use std::str::FromStr;
use std::{sync::Arc, time::Duration};

pub type DbPool = Pool<Sqlite>;

// Registry holds a map of "DB Name" -> "Active Connection Pool"
#[derive(Clone, Default)]
pub struct DbRegistry {
    pub pools: Arc<DashMap<String, DbPool>>,
}

impl DbRegistry {
    /// Gets an existing pool or creates a new one for the given name
    pub async fn get_or_create(&self, db_name: &str) -> Result<DbPool, sqlx::Error> {
        // If pool exists, return it
        if let Some(pool) = self.pools.get(db_name) {
            return Ok(pool.clone());
        }

        // Otherwise, init a new SQLite Pool
        let db_url = format!("sqlite:data/{}.db", db_name);
        let mut opts = SqliteConnectOptions::from_str(&db_url)?
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal); // Wal = Write-Ahead Logging -> Performance

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .acquire_timeout(Duration::from_secs(5))
            .connect_with(opts)
            .await?;

        crate::infra::sqlite::init_db(&pool).await?;

        self.pools.insert(db_name.to_string(), pool.clone());
        Ok(pool)
    }
}

/// Run the schema creattion queries (idempotent)
pub async fn init_db(pool: &DbPool) -> Result<(), sqlx::Error> {
    // enable foreign keys
    sqlx::query("PRAGMA foreign_keys = ON;")
        .execute(pool)
        .await?;

    // categories
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS categories (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            description TEXT
        )",
    )
    .execute(pool)
    .await?;

    // add default category
    sqlx::query("INSERT OR IGNORE INTO categories (name, description) VALUES (?, ?)")
        .bind("unkown")
        .bind("Category not known")
        .execute(pool)
        .await?;

    // transactions table
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS transactions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            booking_date TEXT NOT NULL,
            value_date TEXT NOT NULL,
            status INTEGER NOT NULL,
            payer TEXT NOT NULL,
            payee TEXT NOT NULL,
            purpose TEXT,
            transaction_type INTEGER NOT NULL,
            iban TEXT NOT NULL,
            amount INTEGER NOT NULL,
            creditor_id TEXT,
            mandate_ref TEXT,
            customer_ref TEXT,
            transaction_hash TEXT NOT NULL,
            category INTEGER,
            FOREIGN KEY(category) REFERENCES categories(id) ON DELETE SET NULL ON UPDATE CASCADE
        )",
    )
    .execute(pool)
    .await?;

    Ok(())
}
