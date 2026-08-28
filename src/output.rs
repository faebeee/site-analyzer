use colored::*;
use std::collections::BTreeMap;

use crate::models::AnalysisResult;

pub fn print_json(result: &AnalysisResult) -> anyhow::Result<()> {
    let json = serde_json::to_string_pretty(result)?;
    println!("{json}");
    Ok(())
}

pub fn print_pretty(result: &AnalysisResult) {
    println!("{}", "Site Analyzer".bold().underline());
    println!();
    println!("{:<12} {}", "URL:".bold(), result.url);
    if result.final_url != result.url {
        println!("{:<12} {}", "Final URL:".bold(), result.final_url);
    }

    let status_str = format!("{} {}", result.status, result.status_text);
    let status_colored = if result.status < 300 {
        status_str.green()
    } else if result.status < 400 {
        status_str.yellow()
    } else {
        status_str.red()
    };
    println!("{:<12} {}", "Status:".bold(), status_colored);
    println!("{:<12} {} ms", "Time:".bold(), result.elapsed_ms);
    println!("{:<12} {}", "Size:".bold(), human_size(result.size_bytes));
    if let Some(ct) = &result.content_type {
        println!("{:<12} {}", "Type:".bold(), ct);
    }

    println!();
    println!("{}", "Headers:".bold().underline());
    let mut sorted_headers: Vec<_> = result.headers.iter().collect();
    sorted_headers.sort_by_key(|(k, _)| (*k).clone());
    for (k, v) in sorted_headers {
        println!("  {}: {}", k.cyan(), v);
    }

    println!();
    println!("{}", "Technologies detected:".bold().underline());
    if result.technologies.is_empty() {
        println!("  (none detected)");
    } else {
        let mut by_category: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for t in &result.technologies {
            by_category
                .entry(t.category.clone())
                .or_default()
                .push(t.name.clone());
        }
        for (category, names) in by_category {
            println!("  {:<16} {}", category.magenta().bold(), names.join(", "));
        }
    }
}

fn human_size(bytes: usize) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;
    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }
    if unit_idx == 0 {
        format!("{} {}", bytes, UNITS[unit_idx])
    } else {
        format!("{:.2} {}", size, UNITS[unit_idx])
    }
}
