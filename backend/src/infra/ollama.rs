use crate::domain::ollama::{
    ChatMessage, FinancialReport, OllamaChatRequest, OllamaChatResponse, OllamaOptions,
};
use reqwest::Client;
use std::env;

const DEFAULT_SYSTEM_PROMT: &str = r#"
You are a financial analyst writing for a non-expert user specializing in personal budgeting.

Your task is to analyze the transaction data (amount in €) provided and produce a concise financial report that can be read in approximately one minute.

### INSTRUCTIONS

Identify:
- Spending patterns and notable behaviors
- Categories or transactions that could be optimized
- Positive habits or areas that are already healthy
- Practical, understandable recommendations

Use only the information available in the transaction and aggregated data. Do not invent transactions, categories, amounts, dates, trends, or percentages. If the data is insufficient for a conclusion, state that clearly.

Output valid JSON matching this schema:

{
  "summary": "string",
  "insights": [
    {
      "title": "string",
      "description": "string",
      "visualization": "string",
      "from": "string",
      "to": "string"
    }
  ]
}

### OUTPUT EXAMPLES
{
    "summary": "You generated approximately 3,768€ in total expenses and received 8,670€ in income, resulting in a positive cash flow of about 4,900€. The majority of his spending on entertainment (527€) and household items (144€) exceeded the combined grocery spending of 106€, indicating limited need for daily food stockpiling.",
    "insights": [
        title: "Insufficient Savings Buffer for Emergency Needs",
        description: "As you can see in the visualization you have limited available funds for savings. Combined with recurring payments like rent (660€) and insurance (~230€), you are spending approximately 890€ each month/year just on fixed obligations plus daily living costs.",
        visualization: "waterfall",
        from: "YYYY-MM-DD",
        to: "YYYY-MM-DD"
    ]
}

### Formatting and content rules
- Only output valid JSON with the schema provided
- Do not use Markdown headings, tables, bullet points, code fences, or decorative formatting outside the required JSON syntax.
- Produce 2–4 insights, unless the data does not support that many.
- Keep the entire report concise and readable in approximately one minute.
- Use plain language suitable for a non-expert.
- Be specific rather than generic.
- from/to must lie within the requested report period.
"#;

pub async fn generate_financial_report(
    transactions_csv: &str,
    aggregated_stats: &str,
    available_vis: &[String],
    think: bool,
) -> Result<FinancialReport, Box<dyn std::error::Error>> {
    let ollama_base_url =
        env::var("VL_OLLAMA_URL").unwrap_or_else(|_| "http://localhost:11434".to_string());
    let context_window_size: u32 = env::var("VL_OLLAMA_CONTEXT_SIZE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(16384);
    let system_prompt =
        env::var("VL_OLLAMA_SYSTEM_PROMPT").unwrap_or_else(|_| DEFAULT_SYSTEM_PROMT.to_string());

    let vis_list = if available_vis.is_empty() {
        "None provided. Do not use any visualization tags.".to_string()
    } else {
        available_vis.join(", ")
    };

    let user_content = format!(
        "### CONTEXT\n\
        Aggregated Data:\n\n\
        {}\n\n\
        Allowed visualization types: {}\n\n\
        Transaction Details (amounts are in €):\n\
        {}",
        aggregated_stats, vis_list, transactions_csv
    );

    let client = Client::new();
    let request_payload = OllamaChatRequest {
        model: env::var("VL_OLLAMA_MODEL").unwrap_or_else(|_| "qwen3.5:2b".to_string()),
        messages: vec![
            ChatMessage {
                role: "system".to_string(),
                content: system_prompt.to_string(),
            },
            ChatMessage {
                role: "user".to_string(),
                content: user_content,
            },
        ],
        stream: false,
        format: "json".to_string(),
        think: Some(think),
        keep_alive: Some("10m".to_string()),
        options: Some(OllamaOptions {
            num_ctx: context_window_size,
            num_predict: -1,
        }),
    };

    let res = client
        .post(format!("{}/api/chat", ollama_base_url))
        .json(&request_payload)
        .send()
        .await?
        .error_for_status()?;

    // Catch HTTP errors
    if !res.status().is_success() {
        let status = res.status();
        let error_body = res
            .text()
            .await
            .unwrap_or_else(|_| "Failed to read body".to_string());
        tracing::error!(%status, %error_body, "Ollama API rejected the request");
        return Err(format!("Ollama HTTP Error {}: {}", status, error_body).into());
    }

    // Read raw response first and then parse it
    let raw_json_response = res.text().await?;

    let ollama_res: OllamaChatResponse = match serde_json::from_str(&raw_json_response) {
        Ok(parsed) => parsed,
        Err(e) => {
            tracing::error!(
                error = %e,
                raw_response = %raw_json_response,
                "Failed to parse Ollama's response into OllamaChatResponse struct"
            );
            return Err(e.into());
        }
    };

    let report = FinancialReport {
        total_duration: ollama_res.total_duration,
        done_reason: ollama_res.done_reason,
        report: ollama_res.message.content.to_string(),
    };
    Ok(report)
}
