use super::api::{short_time, FunctionApi};
use crate::display::{self, kv};
use clap::Args;
use reqwest::Method;
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Args)]
pub struct RequestArgs {
    #[arg(long, default_value = "POST")]
    method: String,
    #[arg(long, default_value = "/")]
    path: String,
    #[arg(long, default_value = "", help = "Request body, sent as JSON")]
    data: String,
}

impl RequestArgs {
    pub fn body(&self) -> Value {
        json!({
            "method": self.method,
            "path": self.path,
            "headers": { "content-type": "application/json" },
            "body": self.data,
        })
    }
}

#[derive(Deserialize)]
struct Reply {
    status: u16,
    body: String,
    is_base64: bool,
    logs: String,
    cold_start: bool,
    duration_ms: u64,
}

pub async fn invoke(
    resource_group: &str,
    function: &str,
    request: &RequestArgs,
    queue: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let url = api.function_url(resource_group, function).await?;
    let target = if queue { "jobs" } else { "invoke" };
    let reply = api
        .send(
            Method::POST,
            &format!("{}/{}", url, target),
            Some(&request.body()),
            "calling function...",
        )
        .await?;
    if queue {
        display::success(&format!(
            "queued as job {}",
            reply["job_id"].as_str().unwrap_or_default()
        ));
        return Ok(());
    }
    print_reply(&serde_json::from_value(reply)?);
    Ok(())
}

fn print_reply(reply: &Reply) {
    display::section("Response");
    kv("Status", &reply.status.to_string());
    kv("Duration", &format!("{} ms", reply.duration_ms));
    kv("Start", if reply.cold_start { "cold" } else { "warm" });
    if reply.is_base64 {
        kv("Encoding", "base64");
    }
    println!("\n{}", reply.body);
    if !reply.logs.is_empty() {
        display::section("Log");
        println!("{}", reply.logs.trim_end());
    }
}

#[derive(Deserialize)]
struct Invocation {
    source: String,
    method: String,
    path: String,
    status_code: i32,
    error: Option<String>,
    cold_start: bool,
    duration_ms: i64,
    log: String,
    started_at: String,
}

pub async fn logs(
    resource_group: &str,
    function: &str,
    failed: bool,
    limit: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let url = api.function_url(resource_group, function).await?;
    let mut url = format!("{}/invocations?limit={}", url, limit);
    if failed {
        url.push_str("&failed=true");
    }
    let mut calls: Vec<Invocation> = api.get(&url, "fetching logs...").await?;
    if calls.is_empty() {
        display::info("no calls found");
        return Ok(());
    }
    calls.reverse();
    for call in &calls {
        print_call(call);
    }
    Ok(())
}

fn print_call(call: &Invocation) {
    println!(
        "{}  {}  {} {}  {} ms  {}{}",
        short_time(&call.started_at),
        call.status_code,
        call.method,
        call.path,
        call.duration_ms,
        call.source,
        if call.cold_start { "  cold" } else { "" }
    );
    for line in call
        .error
        .iter()
        .map(String::as_str)
        .chain(call.log.lines())
    {
        println!("    {}", line);
    }
}

#[derive(Deserialize)]
struct Metrics {
    totals: Totals,
}

#[derive(Deserialize)]
struct Totals {
    invocations: i64,
    errors: i64,
    throttled: i64,
    cold_starts: i64,
    average_ms: f64,
    p95_ms: f64,
    gb_seconds: f64,
}

pub async fn metrics(
    resource_group: &str,
    function: &str,
    hours: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let url = api.function_url(resource_group, function).await?;
    let url = format!("{}/metrics?hours={}", url, hours);
    let Metrics { totals } = api.get(&url, "fetching metrics...").await?;

    display::section(&format!("Metrics  /  last {} h", hours));
    kv("Invocations", &totals.invocations.to_string());
    kv("Errors", &totals.errors.to_string());
    kv("Throttled", &totals.throttled.to_string());
    kv("Cold starts", &totals.cold_starts.to_string());
    kv("Average", &format!("{:.0} ms", totals.average_ms));
    kv("p95", &format!("{:.0} ms", totals.p95_ms));
    kv("Compute", &format!("{:.1} GB-seconds", totals.gb_seconds));
    Ok(())
}
