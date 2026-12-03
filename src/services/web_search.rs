use std::collections::HashMap;

use laravel::http::client;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::AppSetting;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub title: String,
    pub url: String,
    pub snippet: String,
    pub source: String,
}

/// Searches Google (Serper / Google Custom Search if configured) or public web search for OBE materials and labs.
pub async fn search_web(query: &str, mode: &str) -> laravel::Result<Vec<SearchResult>> {
    let settings = load_settings_map().await?;
    let refined_query = match mode {
        "praktek" => format!("{query} tutorial praktikum lab hands-on configuration"),
        "materi" => format!("{query} materi kuliah referensi konsep arsitektur"),
        _ => query.to_string(),
    };

    if let Some(serper_key) = settings.get("serper_api_key").filter(|v| !v.is_empty())
        && let Ok(mut results) = search_via_serper(&refined_query, serper_key).await
        && !results.is_empty()
    {
        for r in &mut results {
            r.title = sanitize_search_title(&r.title);
        }
        return Ok(results);
    }

    if let (Some(api_key), Some(cx)) = (
        settings.get("google_search_api_key").filter(|v| !v.is_empty()),
        settings.get("google_search_cx").filter(|v| !v.is_empty()),
    ) && let Ok(mut results) = search_via_google_cse(&refined_query, api_key, cx).await
        && !results.is_empty()
    {
        for r in &mut results {
            r.title = sanitize_search_title(&r.title);
        }
        return Ok(results);
    }

    if let Ok(mut results) = search_via_duckduckgo(&refined_query).await
        && !results.is_empty()
    {
        for r in &mut results {
            r.title = sanitize_search_title(&r.title);
        }
        return Ok(results);
    }

    if let Ok(mut results) = search_via_wikipedia(&refined_query).await
        && !results.is_empty()
    {
        for r in &mut results {
            r.title = sanitize_search_title(&r.title);
        }
        return Ok(results);
    }

    Ok(fallback_curated_results(query, mode))
}

/// Strips noisy file-type/source tags such as `| PDF`, `(PDF)`, `[PDF]`, or `.pdf` from reference titles.
pub fn sanitize_search_title(raw: &str) -> String {
    let mut cleaned = raw.trim().to_string();
    for pat in [
        "(PDF)",
        "(pdf)",
        "(Pdf)",
        "[PDF]",
        "[pdf]",
        "[Pdf]",
        "| PDF",
        "| pdf",
        "| Pdf",
        "|PDF",
        "|pdf",
        "|Pdf",
        "- PDF",
        "- pdf",
        "- Pdf",
        "| Scribd",
        "| Academia.edu",
        "| ResearchGate",
    ] {
        cleaned = cleaned.replace(pat, " ");
    }

    let lower = cleaned.to_lowercase();
    if let Some(idx) = lower.rfind(".pdf") {
        let after = cleaned[idx + 4..].trim();
        if after.is_empty() || after.starts_with(')') || after.starts_with(']') {
            cleaned = format!("{}{}", &cleaned[..idx], &cleaned[idx + 4..]);
        }
    }

    cleaned
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|c: char| matches!(c, '|' | '-' | ':' | ' '))
        .to_string()
}

pub async fn load_settings_map() -> laravel::Result<HashMap<String, String>> {
    let rows = AppSetting::all().await?;
    let mut map = HashMap::new();
    for row in rows {
        if let Some(v) = row.value {
            map.insert(row.key, v);
        }
    }
    for (env_key, setting_key) in [
        ("SERPER_API_KEY", "serper_api_key"),
        ("GOOGLE_SEARCH_API_KEY", "google_search_api_key"),
        ("GOOGLE_SEARCH_CX", "google_search_cx"),
        ("OPENAI_API_KEY", "openai_api_key"),
        ("OPENAI_BASE_URL", "openai_base_url"),
        ("OPENAI_MODEL", "openai_model"),
    ] {
        if !map.contains_key(setting_key)
            && let Ok(val) = std::env::var(env_key)
            && !val.is_empty()
        {
            map.insert(setting_key.to_string(), val);
        }
    }
    Ok(map)
}

async fn search_via_serper(query: &str, api_key: &str) -> Result<Vec<SearchResult>, String> {
    let response = client::post("https://google.serper.dev/search")
        .header("X-API-KEY", api_key)
        .json(serde_json::json!({ "q": query, "gl": "id", "hl": "id", "num": 6 }))
        .timeout(8.seconds())
        .await
        .map_err(|e| e.to_string())?;

    if !response.successful() {
        return Err(format!("Serper status {}", response.status()));
    }

    let body: Value = response.json().map_err(|e| e.to_string())?;
    let organic = body
        .get("organic")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    Ok(organic
        .into_iter()
        .take(6)
        .filter_map(|item| {
            Some(SearchResult {
                title: item.get("title")?.as_str()?.to_string(),
                url: item.get("link")?.as_str()?.to_string(),
                snippet: item.get("snippet").and_then(|s| s.as_str()).unwrap_or("").to_string(),
                source: "Google Search (Serper)".to_string(),
            })
        })
        .collect())
}

async fn search_via_google_cse(query: &str, api_key: &str, cx: &str) -> Result<Vec<SearchResult>, String> {
    let url = format!(
        "https://www.googleapis.com/customsearch/v1?key={}&cx={}&q={}&num=6",
        urlencoding::encode(api_key),
        urlencoding::encode(cx),
        urlencoding::encode(query),
    );
    let response = client::get(&url)
        .timeout(8.seconds())
        .await
        .map_err(|e| e.to_string())?;

    if !response.successful() {
        return Err(format!("Google CSE status {}", response.status()));
    }

    let body: Value = response.json().map_err(|e| e.to_string())?;
    let items = body
        .get("items")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    Ok(items
        .into_iter()
        .take(6)
        .filter_map(|item| {
            Some(SearchResult {
                title: item.get("title")?.as_str()?.to_string(),
                url: item.get("link")?.as_str()?.to_string(),
                snippet: item.get("snippet").and_then(|s| s.as_str()).unwrap_or("").to_string(),
                source: "Google Custom Search".to_string(),
            })
        })
        .collect())
}

async fn search_via_duckduckgo(query: &str) -> Result<Vec<SearchResult>, String> {
    let url = format!("https://html.duckduckgo.com/html/?q={}", urlencoding::encode(query));
    let response = client::get(&url)
        .header(
            "User-Agent",
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36",
        )
        .timeout(8.seconds())
        .await
        .map_err(|e| e.to_string())?;

    if !response.successful() {
        return Err(format!("DuckDuckGo status {}", response.status()));
    }

    let html = response.text();
    let mut results = Vec::new();
    for chunk in html.split("class=\"result__a\"").skip(1).take(6) {
        let href = extract_between(chunk, "href=\"", "\"").unwrap_or_default();
        let raw_title = extract_between(chunk, ">", "</a>").unwrap_or_default();
        let raw_snippet = extract_between(chunk, "class=\"result__snippet\"", "</a>")
            .and_then(|s| s.split_once('>').map(|(_, rest)| rest.to_string()))
            .or_else(|| {
                extract_between(chunk, "class=\"result__snippet\"", "</div>")
                    .and_then(|s| s.split_once('>').map(|(_, rest)| rest.to_string()))
            })
            .unwrap_or_default();

        let title = strip_tags(&raw_title);
        let snippet = strip_tags(&raw_snippet);
        let url_clean = clean_ddg_url(&href);

        if !title.is_empty() && !url_clean.is_empty() {
            results.push(SearchResult {
                title,
                url: url_clean,
                snippet,
                source: "Web Search".to_string(),
            });
        }
    }
    Ok(results)
}

async fn search_via_wikipedia(query: &str) -> Result<Vec<SearchResult>, String> {
    let url = format!(
        "https://id.wikipedia.org/w/api.php?action=query&list=search&srsearch={}&format=json&srlimit=4",
        urlencoding::encode(query)
    );
    let response = client::get(&url)
        .timeout(6.seconds())
        .await
        .map_err(|e| e.to_string())?;

    if !response.successful() {
        return Err(format!("Wikipedia status {}", response.status()));
    }

    let body: Value = response.json().map_err(|e| e.to_string())?;
    let items = body
        .pointer("/query/search")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    Ok(items
        .into_iter()
        .filter_map(|item| {
            let title = item.get("title")?.as_str()?.to_string();
            let snippet = strip_tags(item.get("snippet")?.as_str()?);
            let link = format!(
                "https://id.wikipedia.org/wiki/{}",
                urlencoding::encode(&title.replace(' ', "_"))
            );
            Some(SearchResult {
                title,
                url: link,
                snippet,
                source: "Wikipedia ID".to_string(),
            })
        })
        .collect())
}

fn fallback_curated_results(query: &str, mode: &str) -> Vec<SearchResult> {
    let q = urlencoding::encode(query);
    vec![
        SearchResult {
            title: format!("Referensi {query} — Google Search"),
            url: format!("https://www.google.com/search?q={q}"),
            snippet: format!(
                "Pencarian langsung Google untuk topik {query} ({mode}). Aktifkan Serper / Google CSE di Pengaturan untuk pengambilan snippet otomatis penuh."
            ),
            source: "Google Fallback".to_string(),
        },
        SearchResult {
            title: format!("Google Scholar: {query}"),
            url: format!("https://scholar.google.com/scholar?q={q}"),
            snippet: "Pencarian jurnal dan referensi akademik terbaru untuk daftar pustaka RPS & Bahan Ajar."
                .to_string(),
            source: "Google Scholar".to_string(),
        },
    ]
}

fn extract_between(text: &str, start: &str, end: &str) -> Option<String> {
    let (_, rest) = text.split_once(start)?;
    let (mid, _) = rest.split_once(end)?;
    Some(mid.to_string())
}

fn clean_ddg_url(href: &str) -> String {
    if let Some((_, encoded)) = href.split_once("uddg=") {
        let raw = encoded.split('&').next().unwrap_or(encoded);
        return urlencoding::decode(raw)
            .map(|c| c.into_owned())
            .unwrap_or_else(|_| href.to_string());
    }
    if href.starts_with("//") {
        return format!("https:{href}");
    }
    href.to_string()
}

fn strip_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
