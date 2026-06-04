use candle_core::{Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::bert::{BertModel, Config};
use hf_hub::api::tokio::Api;
use tokenizers::{PaddingParams, Tokenizer, TruncationParams};

pub struct LocalEmbedder {
    model: BertModel,
    tokenizer: Tokenizer,
}

impl LocalEmbedder {
    /// Loads all-minilm-L6-v2 from HuggingFace into memory only when called
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let api = Api::new()?;
        let repo = api.model("sentence-transformers/all-MiniLM-L6-v2".to_string());

        let config_filename = repo.get("config.json").await?;
        tracing::info!("Fetching model.safetensors...");
        let weights_filename = repo.get("model.safetensors").await?;
        let tokenizer_filename = repo.get("tokenizer.json").await?;

        tracing::info!("Loading model into memory...");
        let config = std::fs::read_to_string(config_filename)?;
        let config: Config = serde_json::from_str(&config)?;

        let tokenizer = Tokenizer::from_file(tokenizer_filename).map_err(|e| e.to_string())?;

        let device = Device::Cpu;
        let vb = unsafe {
            VarBuilder::from_mmaped_safetensors(
                &[weights_filename],
                candle_core::DType::F32,
                &device,
            )?
        };
        let model = BertModel::load(vb, &config)?;

        tracing::info!("Model loaded successfully!");
        Ok(Self { model, tokenizer })
    }

    /// Embeds a batch of texts using all-MiniLM-L6-v2
    /// Performs Mean Pooling and L2 Normalization
    pub fn embed_batch(
        &self,
        texts: &[String],
    ) -> Result<Vec<Vec<f32>>, Box<dyn std::error::Error>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        // Configure tokenizer for batching
        let mut tokenizer = self.tokenizer.clone();
        tokenizer.with_padding(Some(PaddingParams::default()));
        let _ = tokenizer.with_truncation(Some(TruncationParams::default()));

        // Encode batch
        let encodings = tokenizer
            .encode_batch(texts.to_vec(), true)
            .map_err(|e| e.to_string())?;

        let batch_size = texts.len();
        let seq_len = encodings[0].get_ids().len();

        let mut token_ids: Vec<u32> = Vec::with_capacity(batch_size * seq_len);
        let mut attention_mask: Vec<f32> = Vec::with_capacity(batch_size * seq_len);

        for enc in &encodings {
            token_ids.extend_from_slice(enc.get_ids());
            // Extract the mask as f32 for the math operations later
            attention_mask.extend(enc.get_attention_mask().iter().map(|&x| x as f32));
        }

        let device = &Device::Cpu;

        // Create Tensors
        let token_ids_tensor = Tensor::from_vec(token_ids, (batch_size, seq_len), device)?;
        let mask_tensor = Tensor::from_vec(attention_mask, (batch_size, seq_len), device)?;
        // Token type ids are just 0s for this model
        let token_type_ids = Tensor::zeros((batch_size, seq_len), candle_core::DType::U32, device)?;

        // Forward Pass through the BERT model -> embeddings [batch_size, seq_len, 384]
        let embeddings =
            self.model
                .forward(&token_ids_tensor, &token_type_ids, Some(&mask_tensor))?;

        // Mean Pooling
        // Expand the mask so we can multiply it against the embeddings
        // to zero out the padding tokens.
        let mask_expanded = mask_tensor.unsqueeze(2)?.broadcast_as(embeddings.shape())?;

        let masked_embeddings = (embeddings * mask_expanded)?;

        // Sum the embeddings along the sequence length (dimension 1)
        let sum_embeddings = masked_embeddings.sum(1)?;

        // Sum the mask to know how many actual tokens were in each sentence
        let sum_mask = mask_tensor.sum_keepdim(1)?;
        let sum_mask_expanded = sum_mask.broadcast_as(sum_embeddings.shape())?;

        // Divide to get the average (Mean Pooling)
        let mean_pooled = (sum_embeddings / sum_mask_expanded)?;

        // L2 Normalization
        let norm = mean_pooled.sqr()?.sum_keepdim(1)?.sqrt()?;
        let normalized_embeddings = mean_pooled.broadcast_div(&norm)?;

        // Convert the Tensor back into standard Rust Vecs
        let result: Vec<Vec<f32>> = normalized_embeddings.to_vec2()?;

        Ok(result)
    }
}
