use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::{FromRow, Type};
use std::fmt;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Type, Serialize, Deserialize)]
#[repr(i32)]
pub enum TxnStatus {
    Cancelled = 0,
    Pending = 1,
    Booked = 2,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Type, Serialize, Deserialize)]
#[repr(i32)]
pub enum TxnType {
    Credit = 0,
    Debit = 1,
}

/// Internal, canonical transaction model
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct DomainTransaction {
    pub id: i64,
    pub booking_date: chrono::NaiveDate,
    pub value_date: chrono::NaiveDate,
    pub status: TxnStatus,
    pub payer: String,
    pub payee: String,
    pub purpose: Option<String>,
    pub transaction_type: TxnType,
    pub iban: String,
    pub amount: i64,
    pub creditor_id: Option<String>,
    pub mandate_ref: Option<String>,
    pub customer_ref: Option<String>,
    pub transaction_hash: String,
    pub tags: Option<Json<Vec<String>>>,
    pub embedding_status: Option<String>,
}

/// Transaction model specific for the embedding phase
#[derive(sqlx::FromRow)]
pub struct EmbeddingTransaction {
    pub id: i64,
    pub payer: String,
    pub payee: String,
    pub purpose: Option<String>,
    pub transaction_type: TxnType,
}

impl fmt::Display for TxnType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TxnType::Credit => write!(f, "Credit"),
            TxnType::Debit => write!(f, "Debit"),
        }
    }
}
