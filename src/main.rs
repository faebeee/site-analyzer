mod detectors;
mod fetcher;
mod models;
mod output;

use anyhow::{bail, Result};
use clap::Parser;
use models::AnalysisResult;

/// Analyze a website: headers, status code, size, and detected technologies.
#[derive(Parser, Debug)]
#[command(name = "site-analyzer", version, about)]
struct Args {
    /// URL to analyze (e.g. https://example.com)
    url: String,

    /// Output results as JSON instead of pretty-printed text
    #[arg(long)]
    json: bool,

    /// Request timeout in seconds
    #[arg(long, default_value_t = 10)]
    timeout: u64,

    /// Skip fetching linked CSS/JS assets (faster, less accurate detection)
    #[arg(long)]
    no_assets: bool,

    /// Max number of assets to fetch for deeper technology detection
    #[arg(long, default_value_t = 6)]
    max_assets: usize,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let target_url = normalize_url(&args.url)?;

    let client = fetcher::build_client(args.timeout)?;
    let page = fetcher::fetch_page(&client, &target_url).await?;

    let is_html = page
        .content_type
        .as_deref()
        .map(|ct| ct.contains("html"))
        .unwrap_or(true);

    let (asset_urls, asset_bodies) = if is_html && !args.no_assets {
        let urls = fetcher::extract_asset_urls(&page.final_url, &page.body, args.max_assets);
        let bodies = fetcher::fetch_assets(&client, &urls).await;
        (urls, bodies)
    } else {
        (Vec::new(), Vec::new())
    };

    let ctx = fetcher::build_page_context(&page, asset_urls, asset_bodies);
    let technologies = detectors::detect(&ctx);

    let result = AnalysisResult {
        url: target_url,
        final_url: page.final_url,
        status: page.status,
        status_text: page.status_text,
        elapsed_ms: page.elapsed_ms,
        size_bytes: page.size_bytes,
        content_type: page.content_type,
        headers: page.headers,
        technologies,
    };

    if args.json {
        output::print_json(&result)?;
    } else {
        output::print_pretty(&result);
    }

    Ok(())
}

fn normalize_url(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        bail!("URL must not be empty");
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        Ok(trimmed.to_string())
    } else {
        Ok(format!("https://{trimmed}"))
    }
}
