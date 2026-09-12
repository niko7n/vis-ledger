use chrono::NaiveDate;
use serde::{Deserialize, Deserializer, de};
use sha2::{Digest, Sha256};

use crate::domain::{
    constants::{CSV_DATE_FORMAT, URL_DATE_FORMAT},
    transaction::{DomainTransaction, TxnStatus, TxnType},
};

/// Represent a single bank (DKB) transaction from the CSV.
#[derive(Debug, Deserialize)]
pub struct CsvTransaction {
    #[serde(rename = "Buchungsdatum")]
    pub booking_date: String,
    #[serde(rename = "Wertstellung")]
    pub value_date: String,
    #[serde(rename = "Status")]
    pub status: String,
    #[serde(rename = "Zahlungspflichtige*r")]
    pub payer: String,
    #[serde(rename = "Zahlungsempfänger*in")]
    pub payee: String,
    #[serde(rename = "Verwendungszweck")]
    pub purpose: String,
    #[serde(rename = "Umsatztyp")]
    pub transaction_type: String,
    #[serde(rename = "IBAN")]
    pub iban: String,
    #[serde(rename = "Betrag (€)")]
    pub amount: String,
    #[serde(rename = "Gläubiger-ID")]
    pub creditor_id: String,
    #[serde(rename = "Mandatsreferenz")]
    pub mandate_ref: String,
    #[serde(rename = "Kundenreferenz")]
    pub customer_ref: String,
}

pub struct ParseResult {
    pub transactions: Vec<DomainTransaction>,
    pub errors: Vec<String>,
}

pub fn parse_csv_to_domain(data: &[u8]) -> ParseResult {
    let csv_data = skip_dkb_preamble(data);

    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(b';')
        .has_headers(true)
        .from_reader(csv_data);

    println!("{:?}", rdr.headers());

    let mut transactions = Vec::new();
    let mut errors = Vec::new();

    // read csv file and parse all transaction into the domain transaction struct
    for (index, result) in rdr.deserialize::<CsvTransaction>().enumerate() {
        let line_num = index + 5; // start after header row

        match result {
            Ok(csv_txn) => match parse_csv_txn_to_domain_txn(&csv_txn) {
                Ok(domain_txn) => transactions.push(domain_txn),
                Err(e) => errors.push(format!("Line {}: Logic error - {}", line_num, e)),
            },
            Err(e) => errors.push(format!("Line {}: Deserialization error - {}", line_num, e)),
        }
    }

    ParseResult {
        transactions,
        errors,
    }
}
/// Helper function to skip the header in the csv
/// NOTE: This will be refactored and the header parsed
fn skip_dkb_preamble(data: &[u8]) -> &[u8] {
    let mut newline_count = 0;

    for (i, byte) in data.iter().enumerate() {
        if *byte == b'\n' {
            newline_count += 1;

            if newline_count == 4 {
                return &data[i + 1..];
            }
        }
    }

    data
}

/// Maps a raw CSV transaction record to a domain-specific transaction model.
pub fn parse_csv_txn_to_domain_txn(
    input: &CsvTransaction,
) -> Result<DomainTransaction, Box<dyn std::error::Error>> {
    let booking_date = parse_date(&input.booking_date, CSV_DATE_FORMAT)?;
    let value_date = parse_date(&input.value_date, CSV_DATE_FORMAT)?;
    let amount = parse_amount_to_cents(&input.amount)?;

    Ok(DomainTransaction {
        id: 0, // will be overwritten by insert in database
        booking_date,
        value_date,
        status: parse_status(&input.status),
        payer: input.payer.clone(),
        payee: input.payee.clone(),
        transaction_type: parse_txn_type(&input.transaction_type),
        purpose: Some(input.purpose.clone()),
        iban: input.iban.clone(),
        amount,
        creditor_id: Some(input.creditor_id.clone()),
        mandate_ref: Some(input.mandate_ref.clone()),
        customer_ref: Some(input.customer_ref.clone()),
        transaction_hash: calculate_csv_txn_hash(input),
        tags: None,
        category: None,
        embedding_status: None,
    })
}

/// Parses a date string using the "DD.MM.YY" format into a NaiveDate.
pub fn parse_date(date_str: &str, format: &str) -> Result<NaiveDate, chrono::ParseError> {
    NaiveDate::parse_from_str(date_str, format)
}

/// Deserializes an url date string to a NaiveDate (Serde helper)
pub fn deserialize_url_date<'de, D>(deserializer: D) -> Result<Option<NaiveDate>, D::Error>
where
    D: Deserializer<'de>,
{
    let opt: Option<String> = Option::deserialize(deserializer)?;

    match opt {
        Some(s) if !s.is_empty() => parse_date(&s, URL_DATE_FORMAT)
            .map(Some)
            .map_err(de::Error::custom),
        _ => Ok(None),
    }
}

/// Maps the raw input status string to the canonical TxnStatus enum.
fn parse_status(txn_status: &str) -> TxnStatus {
    match txn_status {
        "Gebucht" | "BOOKED" => TxnStatus::Booked,
        "Vorgemerkt" | "Pending" => TxnStatus::Pending,
        "Storniert" | "Cancelled" => TxnStatus::Cancelled,
        _ => {
            eprintln!(
                "Warning: Unknown transaction status found: '{}'. Treating as Cancelled.",
                txn_status
            );
            TxnStatus::Cancelled // TODO: 10.10.2025 Default to a safe status or panic/return a Result
        }
    }
}

/// Maps the raw input type string to the canonical TxnType enum.
fn parse_txn_type(txn_type: &str) -> TxnType {
    match txn_type {
        "Eingang" | "CREDIT" => TxnType::Credit,
        "Ausgang" | "DEBIT" => TxnType::Debit,
        _ => {
            // TODO: 12.04.2026 Refactor the error handling
            eprintln!(
                "Warning: Unknown transaction type found: '{}'. Treating as CREDIT.",
                txn_type
            );
            TxnType::Credit
        }
    }
}

/// Parse a localized currency string (e.g. "1.606,80") into integer cents.
/// Returns i64: "1.606,80" → 160680
pub fn parse_amount_to_cents(amount_str: &str) -> Result<i64, Box<dyn std::error::Error>> {
    let parsed_as_float = amount_str
        .replace(".", "")
        .replace(",", ".")
        .parse::<f64>()?;
    let cents = (parsed_as_float * 100.0).round() as i64;
    Ok(cents)
}

pub fn calculate_csv_txn_hash(tx: &CsvTransaction) -> String {
    let mut hasher = Sha256::new();

    hasher.update(&tx.booking_date);
    hasher.update(&tx.value_date);
    hasher.update(&tx.status);
    hasher.update(&tx.payer);
    hasher.update(&tx.payee);
    hasher.update(&tx.purpose);
    hasher.update(&tx.transaction_type);
    hasher.update(&tx.iban);
    hasher.update(&tx.amount);
    hasher.update(&tx.creditor_id);
    hasher.update(&tx.mandate_ref);
    hasher.update(&tx.customer_ref);

    format!("{:x}", hasher.finalize())
}
