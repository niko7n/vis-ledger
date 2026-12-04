use chrono::NaiveDate;
use dashmap::DashMap;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{Pool, Sqlite};
use std::str::FromStr;
use std::{sync::Arc, time::Duration};

use crate::domain::{self, transaction};

pub type DbPool = Pool<Sqlite>;

// Registry holds a map of "DB Name" -> "Active Connection Pool"
#[derive(Clone, Default)]
pub struct DbRegistry {
    pub pools: Arc<DashMap<String, DbPool>>,
}

impl DbRegistry {
    /// Gets an existing pool or creates a new one for the given name
    #[tracing::instrument(skip(self), fields(db_name = %db_name))]
    pub async fn get_or_create(&self, db_name: &str) -> Result<DbPool, sqlx::Error> {
        // If pool exists, return it
        if let Some(pool) = self.pools.get(db_name) {
            tracing::debug!("Using existing database pool for '{}'", db_name);
            return Ok(pool.clone());
        }

        // Otherwise, init a new SQLite Pool
        tracing::info!("Creating new database pool for '{}'", db_name);
        let db_url = format!("sqlite:data/{}.db", db_name);
        let opts = SqliteConnectOptions::from_str(&db_url)?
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
#[tracing::instrument(skip(pool))]
pub async fn init_db(pool: &DbPool) -> Result<(), sqlx::Error> {
    tracing::debug!("Initializing database schema");

    // enable foreign keys
    sqlx::query("PRAGMA foreign_keys = ON;")
        .execute(pool)
        .await?;

    create_tables(pool).await?;

    Ok(())
}

/// Insert a transaction if it doesn't already exist.
/// Returns Ok(()) on success (or if the transaction already exists).
#[tracing::instrument(skip(pool, tx), fields(hash = %tx.transaction_hash))]
pub async fn insert_transaction(
    tx: &transaction::DomainTransaction,
    pool: &DbPool,
) -> Result<(), Box<dyn std::error::Error>> {
    if transaction_exists(&tx.transaction_hash, pool).await? {
        return Ok(());
    }

    sqlx::query(
        "INSERT INTO transactions (
            booking_date,
            value_date,
            status,
            payer,
            payee,
            purpose,
            transaction_type,
            iban,
            amount,
            creditor_id,
            mandate_ref,
            customer_ref,
            transaction_hash,
            embedding_status
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?);",
    )
    .bind(tx.booking_date)
    .bind(tx.value_date)
    .bind(tx.status as i32)
    .bind(&tx.payer)
    .bind(&tx.payee)
    .bind(&tx.purpose)
    .bind(tx.transaction_type)
    .bind(&tx.iban)
    .bind(tx.amount)
    .bind(&tx.creditor_id)
    .bind(&tx.mandate_ref)
    .bind(&tx.customer_ref)
    .bind(&tx.transaction_hash)
    .bind("PENDING")
    .execute(pool)
    .await?;

    Ok(())
}

/// Check whether a transaction with the given hash exists.
pub async fn transaction_exists(tx_hash: &str, pool: &DbPool) -> Result<bool, sqlx::Error> {
    let count: Option<i64> =
        sqlx::query_scalar("SELECT COUNT(*) FROM transactions WHERE transaction_hash = ?;")
            .bind(tx_hash)
            .fetch_one(pool)
            .await?;

    Ok(count.map(|c| c > 0).unwrap_or(false))
}

/// Update a list of tags for a single transaction
/// This replaces all exisitng tags for the transaction with the new list.
#[tracing::instrument(skip(pool, tags))]
pub async fn update_transaction_tags(
    tx_id: i64,
    tags: Vec<String>,
    pool: &DbPool,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    // Clear existing tags
    sqlx::query("DELETE FROM transaction_tags WHERE transaction_id = ?")
        .bind(tx_id)
        .execute(&mut *tx)
        .await?;

    for tag_name in tags {
        sqlx::query("INSERT OR IGNORE INTO tags (name) VALUES (?)")
            .bind(&tag_name)
            .execute(&mut *tx)
            .await?;

        let tag_id: i64 = sqlx::query_scalar("SELECT id FROM tags WHERE name = ?")
            .bind(&tag_name)
            .fetch_one(&mut *tx)
            .await?;

        sqlx::query("INSERT INTO transaction_tags (transaction_id, tag_id) VALUES (?, ?)")
            .bind(tx_id)
            .bind(tag_id)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;
    Ok(())
}

/// Fetch all tags that are assigned to at least one transaction, most used first
pub async fn fetch_tags(pool: &DbPool) -> Result<Vec<transaction::TagUsage>, sqlx::Error> {
    let tags = sqlx::query_as::<_, transaction::TagUsage>(
        r#"
        SELECT tg.name, COUNT(tt.transaction_id) AS usage
        FROM tags tg
        JOIN transaction_tags tt ON tt.tag_id = tg.id
        GROUP BY tg.id
        ORDER BY usage DESC, tg.name ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    Ok(tags)
}

/// Update the transaction category
#[tracing::instrument(skip(pool, category))]
pub async fn update_transaction_category(
    tx_id: i64,
    category: Option<transaction::TxnCategory>,
    pool: &DbPool,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE transactions SET category = ? WHERE id = ?")
        .bind(category.map(|c| c as i32)) // set column to NULL when no valid category is given
        .bind(tx_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Fetch a single transaction by its unique ID.
pub async fn fetch_transaction_by_id(
    tx_id: i64,
    pool: &DbPool,
) -> Result<transaction::DomainTransaction, sqlx::Error> {
    let tx = sqlx::query_as::<_, transaction::DomainTransaction>(
        r#"
        SELECT
            t.id, t.booking_date, t.value_date, t.status, t.payer, t.payee,
            t.purpose, t.transaction_type, t.iban, t.amount, t.creditor_id,
            t.mandate_ref, t.customer_ref, t.transaction_hash, t.embedding_status,
            t.category,
            COALESCE(
                (SELECT json_group_array(tg.name)
                FROM transaction_tags tt
                JOIN tags tg ON tg.id = tt.tag_id
                WHERE tt.transaction_id = t.id),
                '[]'
            ) AS tags
        FROM transactions t WHERE id = ?;
        "#,
    )
    .bind(tx_id)
    .fetch_one(pool)
    .await?;

    Ok(tx)
}

/// Fetch transactions with less fields where booking_date is between `from` and `to` (inclusive).
/// Dates are expected to be in the same format used when inserting (the `common::format_date` output).
pub async fn fetch_report_transactions_by_date_range(
    from: &Option<NaiveDate>,
    to: &Option<NaiveDate>,
    pool: &DbPool,
) -> Result<Vec<transaction::ReportTransaction>, sqlx::Error> {
    let transactions = sqlx::query_as::<_, transaction::ReportTransaction>(
        r#"
        SELECT
            t.booking_date, t.payer, t.payee,
            (CAST(t.amount AS REAL) / 100.0) AS amount,
            t.category,
            COALESCE(
                (SELECT json_group_array(tg.name)
                FROM transaction_tags tt
                JOIN tags tg ON tg.id = tt.tag_id
                WHERE tt.transaction_id = t.id),
                '[]'
            ) AS tags
        FROM transactions t
        WHERE (? IS NULL OR t.booking_date >= ?)
          AND (? IS NULL OR t.booking_date <= ?)
        ORDER BY t.booking_date DESC, t.id ASC
        "#,
    )
    .bind(from) // For ? IS NULL
    .bind(from) // For booking_date >= ?
    .bind(to) // For ? IS NULL
    .bind(to) // For booking_date <= ?
    .fetch_all(pool)
    .await?;

    Ok(transactions)
}

// Fetch all transactions that are embedded and don't have any tags
pub async fn fetch_untagged_transactions(
    pool: &DbPool,
) -> Result<Vec<transaction::DomainTransaction>, sqlx::Error> {
    let transactions = sqlx::query_as::<_, transaction::DomainTransaction>(
        r#"
        SELECT
            t.id, t.booking_date, t.value_date, t.status, t.payer, t.payee,
            t.purpose, t.transaction_type, t.iban, t.amount, t.creditor_id,
            t.mandate_ref, t.customer_ref, t.transaction_hash, t.embedding_status,
            t.category,
            COALESCE(
                (SELECT json_group_array(tg.name)
                FROM transaction_tags tt
                JOIN tags tg ON tg.id = tt.tag_id
                WHERE tt.transaction_id = t.id),
                '[]'
            ) AS tags
        FROM transactions t
        WHERE t.embedding_status = 'COMPLETED'
            AND NOT EXISTS (
                SELECT 1
                FROM transaction_tags tt
                WHERE tt.transaction_id = t.id
            )
        ORDER BY t.booking_date DESC, t.id ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    Ok(transactions)
}

/// Fetch transactions where booking_date is between `from` and `to` (inclusive).
/// Dates are expected to be in the same format used when inserting (the `common::format_date` output).
pub async fn fetch_transactions_by_date_range(
    from: &Option<NaiveDate>,
    to: &Option<NaiveDate>,
    after_id: Option<i64>,
    limit: i64,
    pool: &DbPool,
) -> Result<Vec<transaction::DomainTransaction>, sqlx::Error> {
    let transactions = sqlx::query_as::<_, transaction::DomainTransaction>(
        r#"
        WITH cursor_row AS (
            SELECT booking_date, id FROM transactions WHERE id = ?
        )
        SELECT
            t.id, t.booking_date, t.value_date, t.status, t.payer, t.payee,
            t.purpose, t.transaction_type, t.iban, t.amount, t.creditor_id,
            t.mandate_ref, t.customer_ref, t.transaction_hash, t.embedding_status,
            t.category,
            COALESCE(
                (SELECT json_group_array(tg.name)
                FROM transaction_tags tt
                JOIN tags tg ON tg.id = tt.tag_id
                WHERE tt.transaction_id = t.id),
                '[]'
            ) AS tags
        FROM transactions t
        LEFT JOIN cursor_row c ON TRUE
        WHERE (? IS NULL OR t.booking_date >= ?)
          AND (? IS NULL OR t.booking_date <= ?)
          AND (
            ? IS NULL OR
            (t.booking_date, t.id) < (c.booking_date, c.id)
          AND t.status != 0
        )
        ORDER BY t.booking_date DESC, t.id ASC
        LIMIT ?
        "#,
    )
    .bind(after_id)
    .bind(from) // For ? IS NULL
    .bind(from) // For booking_date >= ?
    .bind(to) // For ? IS NULL
    .bind(to) // For booking_date <= ?
    .bind(after_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;

    Ok(transactions)
}

/// Booked/pending transactions in [from, to], ordered by booking_date ASC.
pub async fn fetch_metric_transactions(
    from: NaiveDate,
    to: NaiveDate,
    pool: &DbPool,
) -> Result<Vec<domain::report::MetricTxn>, sqlx::Error> {
    sqlx::query_as::<_, domain::report::MetricTxn>(
        r#"
        SELECT
            t.booking_date,
            t.amount,
            t.category,
        COALESCE(
                (SELECT json_group_array(tg.name)
                 FROM transaction_tags tt
                 JOIN tags tg ON tg.id = tt.tag_id
                 WHERE tt.transaction_id = t.id),
                '[]'
            ) AS tags
        FROM transactions t
        WHERE t.status != 0
          AND t.booking_date BETWEEN ? AND ?
        ORDER BY t.booking_date ASC, t.id ASC
        "#,
    )
    .bind(from)
    .bind(to)
    .fetch_all(pool)
    .await
}

/// Select the earlist booking date from all transactions that were not cancelled
pub async fn fetch_earliest_booking_date(pool: &DbPool) -> Result<Option<NaiveDate>, sqlx::Error> {
    sqlx::query_scalar::<_, Option<NaiveDate>>(
        "SELECT MIN(booking_date) FROM transactions WHERE status != 0",
    )
    .fetch_one(pool)
    .await
}

/// Creates the tables for the database, if not yet present
async fn create_tables(pool: &DbPool) -> Result<(), sqlx::Error> {
    // categories
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS tags (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            description TEXT
        )",
    )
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
            transaction_hash TEXT NOT NULL UNIQUE,
            embedding_status TEXT,
            category INTEGER
        );",
    )
    .execute(pool)
    .await?;

    // Junction table for the N:M relationship between transactions and tags
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS transaction_tags (
            transaction_id INTEGER NOT NULL,
            tag_id INTEGER NOT NULL,
            PRIMARY KEY (transaction_id, tag_id),
            FOREIGN KEY (transaction_id) REFERENCES transactions (id) ON DELETE CASCADE,
            FOREIGN KEY (tag_id) REFERENCES tags (id) ON DELETE CASCADE
        );",
    )
    .execute(pool)
    .await?;

    Ok(())
}
