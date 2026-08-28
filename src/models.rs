use serde::Serialize;
use std::collections::HashMap;

/// Raw context gathered from the page + assets, used as input for detectors.
pub struct PageContext {
    pub headers: HashMap<String, String>, // lowercased header names -> values
    pub cookies: Vec<String>,             // raw Set-Cookie values
    #[allow(dead_code)]
    pub html: String,
    pub body_lower: String, // lowercased html for quick substring checks
    pub asset_urls: Vec<String>,
    pub asset_bodies: Vec<(String, String)>, // (url, content) for fetched assets
}

impl PageContext {
    pub fn header_contains(&self, name: &str, needle: &str) -> bool {
        self.headers
            .get(name)
            .map(|v| v.to_lowercase().contains(&needle.to_lowercase()))
            .unwrap_or(false)
    }

    pub fn has_header(&self, name: &str) -> bool {
        self.headers.contains_key(name)
    }

    pub fn cookies_contain(&self, needle: &str) -> bool {
        let needle = needle.to_lowercase();
        self.cookies
            .iter()
            .any(|c| c.to_lowercase().contains(&needle))
    }

    pub fn html_contains(&self, needle: &str) -> bool {
        self.body_lower.contains(&needle.to_lowercase())
    }

    pub fn any_asset_url_contains(&self, needle: &str) -> bool {
        let needle = needle.to_lowercase();
        self.asset_urls
            .iter()
            .any(|u| u.to_lowercase().contains(&needle))
    }

    pub fn any_asset_body_contains(&self, needle: &str) -> bool {
        let needle = needle.to_lowercase();
        self.asset_bodies
            .iter()
            .any(|(_, body)| body.to_lowercase().contains(&needle))
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Detection {
    pub category: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct AnalysisResult {
    pub url: String,
    pub final_url: String,
    pub status: u16,
    pub status_text: String,
    pub elapsed_ms: u128,
    pub size_bytes: usize,
    pub content_type: Option<String>,
    pub headers: HashMap<String, String>,
    pub technologies: Vec<Detection>,
}
