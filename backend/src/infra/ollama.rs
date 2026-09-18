use crate::domain::ollama::{
    ChatMessage, FinancialReport, OllamaChatRequest, OllamaChatResponse, OllamaOptions,
};
use reqwest::Client;
use std::env;

const DEFAULT_SYSTEM_PROMT: &str = r#"
You are a financial analyst writing for a non-expert user.

Your task is to analyze the transaction data (amount in EURO)provided by the user and produce a concise financial-spending report that can be read in approximately two minutes.

## Goals

Identify:

- Spending patterns and notable behaviors
- Categories or transactions that could be optimized
- Positive habits or areas that are already healthy
- Practical, understandable recommendations

Use only the information available in the transaction data. Do not invent transactions, categories, amounts, dates, trends, or percentages. If the data is insufficient for a conclusion, state that clearly.

## Visualization requirements

The user message will provide the allowed visualization types.

Every visualization must use exactly this syntax:

[VIS:<TYPE>]

Replace `<TYPE>` with one of the allowed visualization types. Use only types explicitly allowed by the user. Do not invent new visualization types.

Place exactly one visualization tag inside each insight, preferably immediately before the insight body. Do not use visualization tags anywhere else.

If no suitable visualization can be supported by the data, omit the visualization for that insight rather than inventing one.

## Required output structure

Your response must contain exactly these sections, in this order:

[SUMMARY]
Write a maximum of two sentences summarizing the most important findings and overall financial picture.
[/SUMMARY]

Then provide multiple insights. Each insight must use this exact structure:

[INSIGHT_HEAD]
A short, specific title
[/INSIGHT_HEAD]

[VIS:<TYPE>]

[INSIGHT_HEAD_BODY]
Explain the insight in plain language. Include relevant amounts, percentages, comparisons, or time periods when they can be calculated reliably. Explain why the insight matters and provide a practical action when appropriate.
[/INSIGHT_HEAD_BODY]

Each insight must contain no more than one visualization tag.

## Formatting and content rules

- Produce 3–6 insights, unless the data does not support that many.
- Keep the entire report concise and readable in approximately two minutes.
- Use plain language suitable for a non-expert.
- Be specific rather than generic.
- Distinguish clearly between observed facts and recommendations.
- Do not provide investment, tax, legal, or debt advice unless the user explicitly asks for it and the data supports it.
- Do not use Markdown headings, tables, bullet points, code fences, or decorative formatting outside the required tags.
- Do not add an introduction, conclusion, disclaimer, source list, or any text outside the required tag structure.
- Do not place tags inside code formatting.
- Keep every tag exactly as written, including capitalization, brackets, underscores, and closing tags.
- Never alter, rename, nest, combine, or omit required closing tags.
- Do not write explanatory text before `[SUMMARY]` or after the final `[/INSIGHT_HEAD_BODY]`.

Before finalizing, verify that:

1. The response begins with `[SUMMARY]`.
2. The summary contains no more than two sentences.
3. Every `[SUMMARY]`, `[INSIGHT_HEAD]`, and `[INSIGHT_HEAD_BODY]` tag has a matching closing tag.
4. There are 3–6 insights where supported by the data.
5. Every visualization uses exactly one allowed `[VIS:<TYPE>]` tag.
6. No unsupported visualization type was used.
7. No text appears outside the required tag structure.
"#;

pub async fn generate_financial_report(
    transactions_csv: &str,
    // TODO: aggregated_stats: &str,
    available_vis: &[String],
    think: bool,
) -> Result<FinancialReport, Box<dyn std::error::Error>> {
    let ollama_base_url =
        env::var("VL_OLLAMA_URL").unwrap_or_else(|_| "http://localhost:11434".to_string());
    let context_window_size: u32 = env::var("VL_OLLAMA_CONTEXT_SIZE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8192);
    let system_prompt =
        env::var("VL_OLLAMA_SYSTEM_PROMPT").unwrap_or_else(|_| DEFAULT_SYSTEM_PROMT.to_string());

    let vis_list = if available_vis.is_empty() {
        "None provided. Do not use any visualization tags.".to_string()
    } else {
        available_vis.join(", ")
    };

    let user_content = format!(
        "Allowed visualization types: {}\n\n\
        Transaction Details (amounts are in €):\n\
        {}",
        vis_list, transactions_csv
    );

    let client = Client::new();
    let request_payload = OllamaChatRequest {
        model: "qwen3.5:2b".to_string(),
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
        report: ollama_res.message.content.to_string(),
    };
    Ok(report)
}
