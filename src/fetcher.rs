use anyhow::{Context, Result};
use reqwest::Client;
use scraper::{Html, Selector};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use url::Url;

use crate::models::PageContext;

pub struct FetchedPage {
    pub final_url: String,
    pub status: u16,
    pub status_text: String,
    pub elapsed_ms: u128,
    pub size_bytes: usize,
    pub content_type: Option<String>,
    pub headers: HashMap<String, String>,
    pub body: String,
}

pub fn build_client(timeout_secs: u64) -> Result<Client> {
    Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .redirect(reqwest::redirect::Policy::limited(10))
        .user_agent(
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) \
             Chrome/126.0.0.0 Safari/537.36 site-analyzer/0.1",
        )
        .build()
        .context("failed to build HTTP client")
}

pub async fn fetch_page(client: &Client, target_url: &str) -> Result<FetchedPage> {
    let start = Instant::now();
    let resp = client
        .get(target_url)
        .send()
        .await
        .with_context(|| format!("failed to GET {target_url}"))?;

    let final_url = resp.url().to_string();
    let status = resp.status().as_u16();
    let status_text = resp
        .status()
        .canonical_reason()
        .unwrap_or("")
        .to_string();

    let mut headers = HashMap::new();
    for (k, v) in resp.headers().iter() {
        let val = v.to_str().unwrap_or("").to_string();
        headers
            .entry(k.as_str().to_lowercase())
            .and_modify(|existing: &mut String| {
                existing.push_str(", ");
                existing.push_str(&val);
            })
            .or_insert(val);
    }

    let content_type = headers.get("content-type").cloned();

    let body_bytes = resp
        .bytes()
        .await
        .context("failed to read response body")?;
    let size_bytes = body_bytes.len();
    let body = String::from_utf8_lossy(&body_bytes).to_string();

    let elapsed_ms = start.elapsed().as_millis();

    Ok(FetchedPage {
        final_url,
        status,
        status_text,
        elapsed_ms,
        size_bytes,
        content_type,
        headers,
        body,
    })
}

/// Extract same-origin/CDN asset URLs (scripts + stylesheets) worth inspecting.
pub fn extract_asset_urls(base: &str, html: &str, limit: usize) -> Vec<String> {
    let document = Html::parse_document(html);
    let script_sel = Selector::parse("script[src]").unwrap();
    let link_sel = Selector::parse("link[rel=stylesheet][href]").unwrap();

    let base_url = match Url::parse(base) {
        Ok(u) => u,
        Err(_) => return Vec::new(),
    };

    let mut urls = Vec::new();

    for el in document.select(&script_sel) {
        if let Some(src) = el.value().attr("src") {
            if let Ok(resolved) = base_url.join(src) {
                urls.push(resolved.to_string());
            }
        }
    }
    for el in document.select(&link_sel) {
        if let Some(href) = el.value().attr("href") {
            if let Ok(resolved) = base_url.join(href) {
                urls.push(resolved.to_string());
            }
        }
    }

    urls.truncate(limit);
    urls
}

pub async fn fetch_assets(client: &Client, urls: &[String]) -> Vec<(String, String)> {
    let mut results = Vec::new();
    let futures = urls.iter().map(|u| fetch_one_asset(client, u.clone()));
    let fetched = futures::future::join_all(futures).await;
    for r in fetched.into_iter().flatten() {
        results.push(r);
    }
    results
}

async fn fetch_one_asset(client: &Client, url: String) -> Option<(String, String)> {
    let resp = client.get(&url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let bytes = resp.bytes().await.ok()?;
    // Cap size to avoid downloading huge bundles fully into memory/time.
    let capped = &bytes[..bytes.len().min(200_000)];
    let text = String::from_utf8_lossy(capped).to_string();
    Some((url, text))
}

pub fn build_page_context(
    page: &FetchedPage,
    asset_urls: Vec<String>,
    asset_bodies: Vec<(String, String)>,
) -> PageContext {
    let cookies: Vec<String> = page
        .headers
        .get("set-cookie")
        .map(|v| v.split(", ").map(|s| s.to_string()).collect())
        .unwrap_or_default();

    PageContext {
        headers: page.headers.clone(),
        cookies,
        html: page.body.clone(),
        body_lower: page.body.to_lowercase(),
        asset_urls,
        asset_bodies,
    }
}
