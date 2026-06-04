use crate::domain::transaction::EmbeddingTransaction;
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
        let texts_to_embed: Vec<String> = pending_txs
            .iter()
            .map(|tx| {
                format!(
                    "{} to {} from {}; purpose: {}",
                    tx.transaction_type,
                    tx.payee,
                    tx.payer,
                    tx.purpose.as_deref().unwrap_or("")
                )
            })
            .collect();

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
