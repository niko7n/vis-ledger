use crate::domain::transaction::{EmbeddingTransaction, TxnType};
use crate::infra::embedder::LocalEmbedder;
use crate::infra::lancedb::LanceRegistry;
use crate::infra::sqlite::DbPool;

pub async fn run_embedding_worker(
    sqlite_pool: DbPool,
    lance_registry: LanceRegistry,
    db_name: String,
) {
    // Lazy load the embedder
    tracing::info!("Initialize the embedder for {}", db_name);
    let embedder = match LocalEmbedder::new().await {
        Ok(e) => e,
        Err(e) => {
            tracing::error!("Failed to load embedder: {}", e);
            return;
        }
    };

    loop {
        // Fetch PENDING transactions from the SQLite (Batch of 50)
        let pending_txs_query = sqlx::query_as::<_, EmbeddingTransaction>(
            "SELECT id, payer, payee, purpose, transaction_type FROM transactions WHERE embedding_status = 'PENDING' LIMIT 50",
        )
        .fetch_all(&sqlite_pool)
        .await;

        let pending_txs = match pending_txs_query {
            Ok(txs) => txs,
            Err(e) => {
                tracing::error!("SQLx query failed: {}", e);
                break;
            }
        };

        if pending_txs.is_empty() {
            break;
        }

        // Prepare text and embed
        let texts_to_embed: Vec<String> = pending_txs.iter().map(embedding_text).collect();
        let ids: Vec<i64> = pending_txs.iter().map(|tx| tx.id).collect();

        // Generate embeddings
        tracing::info!("Embedding {} transactions...", texts_to_embed.len());
        let embeddings = embedder.embed_batch(&texts_to_embed).unwrap();

        // Insert into LanceDB
        if let Err(e) = lance_registry
            .insert(&db_name, ids.clone(), embeddings)
            .await
        {
            tracing::error!("Failed to insert into LanceDB: {}", e);
            continue;
        }

        for id in ids {
            let _ =
                sqlx::query("UPDATE transactions SET embedding_status = 'COMPLETED' WHERE id = ?")
                    .bind(id)
                    .execute(&sqlite_pool)
                    .await;
        }

        tracing::info!(
            "Successfully embedded and synced {} transactions.",
            pending_txs.len()
        );
    }
}

// Helper Functions

/// Build the embedding text
fn embedding_text(tx: &EmbeddingTransaction) -> String {
    let counterparty = match tx.transaction_type {
        TxnType::Debit => &tx.payee,
        TxnType::Credit => &tx.payer,
    };
    let purpose = normalize(tx.purpose.as_deref().unwrap_or(""));
    format!("{} {}", normalize(counterparty), purpose)
        .trim()
        .to_string()
}

/// Lowercases and drops tokens without meaning (reference numbers, IBANs)
fn normalize(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || matches!(c, '/' | ',' | ';' | ':' | '+' | '*'))
        .map(|t| t.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|t| {
            let digits = t.chars().filter(|c| c.is_ascii_digit()).count();
            digits < 5 && t.chars().any(char::is_alphabetic)
        })
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

// TEST
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_drops_dates_and_card_numbers() {
        assert_eq!(
            normalize("REWE Markt GmbH//DE 2024-03-01T12:00 Kartennr. 4871********1234"),
            "rewe markt gmbh de kartennr"
        );
    }

    #[test]
    fn normalize_drops_ibans_and_reference_numbers() {
        assert_eq!(
            normalize("Miete Oktober 2026 DE5812345678910 Ref. 202345"),
            "miete oktober ref"
        );
    }

    #[test]
    fn normalize_keeps_umlauts_and_short_codes() {
        assert_eq!(normalize("Bäckerei Müller A1"), "bäckerei müller a1");
    }

    #[test]
    fn normalize_handles_empty_input() {
        assert_eq!(normalize(""), "");
        assert_eq!(normalize("  //  2024-01-01 "), "");
    }

    #[test]
    fn embedding_text_uses_counterparty() {
        let debit = EmbeddingTransaction {
            id: 1,
            payer: "Max Mustermann".to_string(),
            payee: "Watcher International B.V.".to_string(),
            purpose: Some("Abo 2026-10".to_string()),
            transaction_type: TxnType::Debit,
        };
        assert_eq!(
            embedding_text(&debit),
            "watcher international b.v abo"
        );

        let credit = EmbeddingTransaction {
            id: 2,
            payer: "Uni Musterstadt".to_string(),
            payee: "Max Mustermann".to_string(),
            purpose: None,
            transaction_type: TxnType::Credit,
        };
        assert_eq!(embedding_text(&credit), "uni musterstadt");
    }
}
