use super::api::{short_time, FunctionApi};
use crate::display::{self, Table};
use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::Method;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Deserialize)]
struct Version {
    id: String,
    number: i32,
    image: String,
    size_bytes: i64,
    created_at: String,
    active: bool,
}

fn artifact(
    archive: Option<PathBuf>,
    image: Option<String>,
) -> Result<Value, Box<dyn std::error::Error>> {
    if let Some(image) = image {
        return Ok(json!({ "image": image }));
    }
    let path = archive.ok_or("pass a zip archive or --image")?;
    let code =
        std::fs::read(&path).map_err(|e| format!("could not read {}: {}", path.display(), e))?;
    Ok(json!({ "code_base64": STANDARD.encode(code) }))
}

pub async fn deploy(
    resource_group: &str,
    function: &str,
    archive: Option<PathBuf>,
    image: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let body = artifact(archive, image)?;
    let api = FunctionApi::connect()?;
    let url = api.function_url(resource_group, function).await?;
    api.send(
        Method::POST,
        &format!("{}/versions", url),
        Some(&body),
        "deploying version...",
    )
    .await?;
    display::success(&format!("new version of {} is active", function));
    Ok(())
}

async fn fetch(api: &FunctionApi, url: &str) -> Result<Vec<Version>, Box<dyn std::error::Error>> {
    api.get(&format!("{}/versions", url), "fetching versions...")
        .await
}

pub async fn list(resource_group: &str, function: &str) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let url = api.function_url(resource_group, function).await?;
    let versions = fetch(&api, &url).await?;

    display::section("Versions");
    if versions.is_empty() {
        display::info("no version yet, add one with: csfx functions deploy");
        return Ok(());
    }
    let mut table = Table::new(vec!["VERSION", "STATE", "IMAGE", "CODE", "DEPLOYED (UTC)"]);
    for version in versions {
        table.add_row(vec![
            version.number.to_string(),
            if version.active { "active" } else { "inactive" }.to_string(),
            version.image,
            format!("{} KB", version.size_bytes / 1024),
            short_time(&version.created_at),
        ]);
    }
    table.print();
    Ok(())
}

pub async fn promote(
    resource_group: &str,
    function: &str,
    number: i32,
) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let url = api.function_url(resource_group, function).await?;
    let version = fetch(&api, &url)
        .await?
        .into_iter()
        .find(|version| version.number == number)
        .ok_or_else(|| format!("version not found: {}", number))?;
    api.send(
        Method::POST,
        &format!("{}/versions/{}/promote", url, version.id),
        None,
        "activating version...",
    )
    .await?;
    display::success(&format!("version {} of {} is active", number, function));
    Ok(())
}
