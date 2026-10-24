use dashmap::DashMap;
use lancedb::{
    Connection, connect,
    query::{ExecutableQuery, QueryBase},
};
use std::sync::Arc;

use arrow_array::{Array, FixedSizeListArray, Float32Array, Int64Array, RecordBatch};
use arrow_schema::{DataType, Field, Schema};
use futures::TryStreamExt;

const EMBEDDING_DIM: i32 = 384; // all-MiniLM-L6-v2 output dimension
const TABLE_NAME: &str = "embeddings";

#[derive(Clone, Default)]
pub struct LanceRegistry {
    // Arc is a thread-safe reference-counting pointer
    pub connections: Arc<DashMap<String, Connection>>,
}

impl LanceRegistry {
    pub async fn get_or_create(&self, db_name: &str) -> Result<Connection, lancedb::Error> {
        if let Some(conn) = self.connections.get(db_name) {
            return Ok(conn.clone());
        }

        // Create .lance folder right next to sqlite
        let uri = format!("data/{}.lance", db_name);
        let conn = connect(&uri).execute().await?;

        self.connections.insert(db_name.to_string(), conn.clone());
        Ok(conn)
    }

    /// Find a vector by id and return it
    pub async fn get_vector_by_id(
        &self,
        db_name: &str,
        target_id: i64,
    ) -> Result<Option<Vec<f32>>, Box<dyn std::error::Error>> {
        let conn = self.get_or_create(db_name).await?;
        let table = conn.open_table(TABLE_NAME).execute().await?;

        let batches: Vec<RecordBatch> = table
            .query()
            .only_if(format!("id = {}", target_id))
            .limit(1)
            .execute()
            .await?
            .try_collect()
            .await?;

        if batches.is_empty() || batches[0].num_rows() == 0 {
            return Ok(None);
        }

        let batch = &batches[0];

        let vector_column = batch
            .column_by_name("vector")
            .expect("Missing 'vector' column in LanceDB schema");

        let list_array = vector_column
            .as_any()
            .downcast_ref::<FixedSizeListArray>()
            .ok_or("Failed to downcast to FixedSizeListArray")?;

        let float_array_ref = list_array.value(0);
        let float_array = float_array_ref
            .as_any()
            .downcast_ref::<Float32Array>()
            .ok_or("Failed to downcast to Float32Array")?;

        let vector = float_array.values().to_vec();

        Ok(Some(vector))
    }

    /// Inserts a batch of SQLite IDs and their corresponding text embeddings into LanceDB
    pub async fn insert(
        &self,
        db_name: &str,
        ids: Vec<i64>,
        embeddings: Vec<Vec<f32>>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.get_or_create(db_name).await?;

        // Define the Schema (id: Int64, vector: FixedSizeList<Float32, 384>)
        let schema = Arc::new(Schema::new(vec![
            Field::new("id", DataType::Int64, false),
            Field::new(
                "vector",
                DataType::FixedSizeList(
                    Arc::new(Field::new("item", DataType::Float32, true)),
                    EMBEDDING_DIM,
                ),
                false,
            ),
        ]));

        // Build the Arrow Arrays
        let id_array = Arc::new(Int64Array::from(ids));

        let flat_embedding: Vec<f32> = embeddings.into_iter().flatten().collect();
        let values_array = Float32Array::from(flat_embedding);
        let item_field = Arc::new(Field::new("item", DataType::Float32, true));
        let vector_array = Arc::new(FixedSizeListArray::try_new(
            item_field,
            EMBEDDING_DIM,
            Arc::new(values_array),
            None, // No nulls at the list level (every row has a vector)
        )?);

        // Create the RecordBatch
        let batch = RecordBatch::try_new(schema.clone(), vec![id_array as _, vector_array as _])?;

        // Upsert Logic: Create table if it doesn't exist, otherwise append
        let table_names = conn.table_names().execute().await?;
        if table_names.contains(&TABLE_NAME.to_string()) {
            // Table exists -> Append data
            let table = conn.open_table(TABLE_NAME).execute().await?;
            table.add(vec![batch]).execute().await?;
        } else {
            // Table doesn't exist -> Create it with our first batch
            conn.create_table(TABLE_NAME, vec![batch]).execute().await?;
        }

        Ok(())
    }

    /// Searches for the nearest neighbors to a query vector
    /// Returns a list of (sqlite_id, distance_score)
    pub async fn search(
        &self,
        db_name: &str,
        query_vector: Vec<f32>,
        candidate_ids: &[i64],
        limit: usize,
    ) -> Result<Vec<(i64, f32)>, Box<dyn std::error::Error>> {
        let conn = self.get_or_create(db_name).await?;
        let table = conn.open_table(TABLE_NAME).execute().await?;

        let id_list = candidate_ids
            .iter()
            .map(i64::to_string)
            .collect::<Vec<_>>()
            .join(",");

        let batches = table
            .query()
            .nearest_to(query_vector)?
            .only_if(format!("id IN ({})", id_list))
            .limit(limit)
            .execute()
            .await?
            .try_collect::<Vec<_>>()
            .await?;

        let mut results = Vec::new();

        for batch in batches {
            let id_array = batch
                .column_by_name("id")
                .expect("Missing 'id' column in LanceDB result")
                .as_any()
                .downcast_ref::<Int64Array>()
                .unwrap();

            let distance_array = batch
                .column_by_name("_distance")
                .expect("Missing '_distance' column in LanceDB result")
                .as_any()
                .downcast_ref::<Float32Array>()
                .unwrap();

            for i in 0..id_array.len() {
                results.push((id_array.value(i), distance_array.value(i)));
            }
        }

        Ok(results)
    }
}
