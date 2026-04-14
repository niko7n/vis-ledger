use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Type};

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

// Internal, canonical transaction model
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
}

// Helper implementations
// impl fmt::Display for TxnStatus {
//     fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
//         match self {
//             TxnStatus::Cancelled => write!(f, "Cancelled"),
//             TxnStatus::Pending => write!(f, "Pending"),
//             TxnStatus::Booked => write!(f, "Booked"),
//         }
//     }
// }

// impl fmt::Display for TxnType {
//     fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
//         match self {
//             TxnType::Credit => write!(f, "Credit"),
//             TxnType::Debit => write!(f, "Debit"),
//         }
//     }
// }
