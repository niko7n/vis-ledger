use serde::{Deserialize, Serialize, Serializer};
use sqlx::{FromRow, Type, types::Json};
use std::collections::BTreeMap;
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

#[derive(
    Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Type, Serialize, Deserialize,
)]
#[repr(i32)]
pub enum TxnCategory {
    // Expenses Group 10-17
    Housing = 10,
    Utilities = 11,
    Food = 12,
    Transportation = 13,
    Health = 14,
    Entertainment = 15,
    Household = 16,
    Savings = 17,
    OtherExpense = 18,

    // Income Group 50-55
    PrimaryEmployment = 50,
    SecondaryFreelance = 51,
    InvestmentIncome = 52,
    Government = 53,
    Gifts = 54,
    OtherIncome = 55,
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
    pub category: Option<TxnCategory>,
    pub tags: Option<Json<Vec<String>>>,
    pub embedding_status: Option<String>,
}

/// Simplified transaction used for the report generation to reduce token usage
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct ReportTransaction {
    pub booking_date: chrono::NaiveDate,
    pub payee: String,
    pub payer: String,
    #[serde(serialize_with = "serialize_euro_amount")]
    pub amount: f64,
    #[serde(serialize_with = "serialize_tags_csv")]
    pub tags: Option<Json<Vec<String>>>,
    pub category: Option<TxnCategory>,
}

/// Aggregated information used for the report generation flow
#[derive(Deserialize, Serialize, Debug)]
pub struct ReportAggregates {
    pub total_spend_euros: String,
    pub total_income_euros: String,
    pub spend_by_category_euros: BTreeMap<String, String>,
    pub income_by_category_euros: BTreeMap<String, String>,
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

/// Existing tag with how often it is used
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct TagUsage {
    pub name: String,
    pub usage: i64,
}

impl fmt::Display for TxnType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TxnType::Credit => write!(f, "Credit"),
            TxnType::Debit => write!(f, "Debit"),
        }
    }
}

impl TxnCategory {
    pub fn is_income(&self) -> bool {
        (*self as i32) >= 50
    }

    pub fn is_expense(&self) -> bool {
        (*self as i32) < 50
    }
}

fn serialize_euro_amount<S>(amount_euro: &f64, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(&format!("{:.2}", amount_euro))
}

fn serialize_tags_csv<S>(tags: &Option<Json<Vec<String>>>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    match tags {
        Some(Json(list)) if !list.is_empty() => serializer.serialize_str(&list.join(";")),
        _ => serializer.serialize_str(""),
    }
}

impl ReportTransaction {
    pub fn into_csv_string(transactions: &[Self]) -> Result<String, Box<dyn std::error::Error>> {
        let mut wtr = csv::WriterBuilder::new()
            .has_headers(true)
            .from_writer(vec![]);
        for txn in transactions {
            wtr.serialize(txn)?;
        }
        Ok(String::from_utf8(wtr.into_inner()?)?)
    }
}
