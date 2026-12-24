use super::api::FunctionApi;
use crate::display::{self, kv};
use reqwest::Method;
use serde::Deserialize;
use serde_json::json;

const MIB_PER_GIB: i64 = 1024;

#[derive(Deserialize)]
struct Quota {
    max_functions: i32,
    max_memory_mib: i64,
    used: Usage,
}

#[derive(Deserialize)]
struct Usage {
    functions: i64,
    memory_mib: i64,
}

pub async fn run(
    resource_group: &str,
    max_functions: Option<i32>,
    max_memory_gib: Option<i64>,
) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let url = format!("{}/function-quota", api.group_url(resource_group));
    let mut quota: Quota = api.get(&url, "fetching limits...").await?;
    if max_functions.is_some() || max_memory_gib.is_some() {
        let body = json!({
            "max_functions": max_functions.unwrap_or(quota.max_functions),
            "max_memory_mib": max_memory_gib.map_or(quota.max_memory_mib, |gib| gib * MIB_PER_GIB),
        });
        let saved = api
            .send(Method::PUT, &url, Some(&body), "saving limits...")
            .await?;
        quota = serde_json::from_value(saved)?;
    }

    display::section("Function limits");
    kv(
        "Functions",
        &format!("{} of {}", quota.used.functions, quota.max_functions),
    );
    kv(
        "Reserved memory",
        &format!("{} of {} MiB", quota.used.memory_mib, quota.max_memory_mib),
    );
    Ok(())
}
