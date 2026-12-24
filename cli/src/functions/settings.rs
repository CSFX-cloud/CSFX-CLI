use super::api::FunctionApi;
use crate::display::{self, kv, Table};
use clap::Args;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;

#[derive(Args)]
pub struct SettingsArgs {
    #[arg(long, help = "File and function, e.g. index.handler")]
    handler: Option<String>,
    #[arg(long, help = "Memory per instance in MiB")]
    memory: Option<i32>,
    #[arg(long, help = "Longest run time of a call in seconds")]
    timeout: Option<i32>,
    #[arg(long, help = "Instances that are always kept warm")]
    min_instances: Option<i32>,
    #[arg(long, help = "Instances that run at the same time at most")]
    max_instances: Option<i32>,
    #[arg(long = "env", value_name = "KEY=VALUE", value_parser = parse_variable)]
    env: Vec<(String, String)>,
}

fn parse_variable(raw: &str) -> Result<(String, String), String> {
    match raw.split_once('=') {
        Some((name, value)) if !name.is_empty() => Ok((name.to_string(), value.to_string())),
        _ => Err("expected KEY=VALUE".to_string()),
    }
}

#[derive(Serialize, Deserialize)]
struct Settings {
    handler: Option<String>,
    memory_mib: i32,
    timeout_seconds: i32,
    min_instances: i32,
    max_instances: i32,
    env_vars: Option<BTreeMap<String, String>>,
}

impl Settings {
    fn for_runtime(runtime: &str) -> Self {
        let handler = match runtime {
            "nodejs" => Some("index.handler".to_string()),
            "python" => Some("main.handler".to_string()),
            _ => None,
        };
        Self {
            handler,
            memory_mib: 256,
            timeout_seconds: 30,
            min_instances: 0,
            max_instances: 10,
            env_vars: None,
        }
    }

    fn apply(&mut self, args: SettingsArgs, removed: &[String]) {
        self.handler = args.handler.or(self.handler.take());
        self.memory_mib = args.memory.unwrap_or(self.memory_mib);
        self.timeout_seconds = args.timeout.unwrap_or(self.timeout_seconds);
        self.min_instances = args.min_instances.unwrap_or(self.min_instances);
        self.max_instances = args.max_instances.unwrap_or(self.max_instances);
        let variables = self.env_vars.get_or_insert_default();
        variables.retain(|name, _| !removed.contains(name));
        variables.extend(args.env);
    }
}

#[derive(Deserialize)]
struct Function {
    id: String,
    name: String,
    runtime: String,
    current_version_id: Option<String>,
    created_at: String,
    #[serde(flatten)]
    settings: Settings,
}

pub async fn list(resource_group: &str) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let url = api.functions_url(resource_group);
    let functions: Vec<Function> = api.get(&url, "fetching functions...").await?;

    display::section("Functions");
    if functions.is_empty() {
        display::info("no functions yet, add one with: csfx functions create");
        return Ok(());
    }
    let mut table = Table::new(vec!["ID", "NAME", "RUNTIME", "MEMORY", "STATE"]);
    for function in functions {
        table.add_row(vec![
            function.id,
            function.name,
            function.runtime,
            format!("{} MiB", function.settings.memory_mib),
            state(function.current_version_id.as_deref()).to_string(),
        ]);
    }
    table.print();
    Ok(())
}

fn state(version: Option<&str>) -> &'static str {
    version.map_or("no version", |_| "active")
}

pub async fn get(resource_group: &str, function: &str) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let url = api.function_url(resource_group, function).await?;
    let function: Function = api.get(&url, "fetching function...").await?;
    print(&function);
    Ok(())
}

fn print(function: &Function) {
    let settings = &function.settings;
    display::section(&format!("Function  /  {}", function.name));
    kv("ID", &function.id);
    kv("State", state(function.current_version_id.as_deref()));
    kv("Runtime", &function.runtime);
    if let Some(handler) = &settings.handler {
        kv("Handler", handler);
    }
    kv("Memory", &format!("{} MiB", settings.memory_mib));
    kv("Timeout", &format!("{} s", settings.timeout_seconds));
    kv(
        "Instances",
        &format!("{} to {}", settings.min_instances, settings.max_instances),
    );
    kv("Created", &super::api::short_time(&function.created_at));
    for (name, value) in settings.env_vars.iter().flatten() {
        kv(name, value);
    }
}

pub async fn create(
    resource_group: &str,
    name: &str,
    runtime: &str,
    args: SettingsArgs,
) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let mut settings = Settings::for_runtime(runtime);
    settings.apply(args, &[]);
    let mut body = json!(settings);
    body["name"] = json!(name);
    body["runtime"] = json!(runtime);
    let url = api.functions_url(resource_group);
    let created = api
        .send(Method::POST, &url, Some(&body), "creating function...")
        .await?;
    print(&serde_json::from_value(created)?);
    println!();
    display::info("upload the code with: csfx functions deploy");
    Ok(())
}

pub async fn update(
    resource_group: &str,
    function: &str,
    args: SettingsArgs,
    removed: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let url = api.function_url(resource_group, function).await?;
    let mut settings: Settings = api.get(&url, "fetching function...").await?;
    settings.apply(args, removed);
    let updated = api
        .send(
            Method::PUT,
            &url,
            Some(&json!(settings)),
            "saving settings...",
        )
        .await?;
    print(&serde_json::from_value(updated)?);
    Ok(())
}

pub async fn delete(
    resource_group: &str,
    function: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let url = api.function_url(resource_group, function).await?;
    api.send(Method::DELETE, &url, None, "deleting function...")
        .await?;
    display::success(&format!("function {} deleted", function));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args() -> SettingsArgs {
        SettingsArgs {
            handler: None,
            memory: Some(512),
            timeout: None,
            min_instances: None,
            max_instances: None,
            env: vec![("B".to_string(), "new".to_string())],
        }
    }

    #[test]
    fn updates_keep_everything_that_is_not_mentioned() {
        let mut settings = Settings::for_runtime("nodejs");
        settings.env_vars = Some(BTreeMap::from([
            ("A".to_string(), "********".to_string()),
            ("B".to_string(), "old".to_string()),
            ("C".to_string(), "gone".to_string()),
        ]));
        settings.apply(args(), &["C".to_string()]);
        assert_eq!(settings.handler.as_deref(), Some("index.handler"));
        assert_eq!((settings.memory_mib, settings.timeout_seconds), (512, 30));
        assert_eq!(
            json!(settings.env_vars),
            json!({ "A": "********", "B": "new" })
        );
    }

    #[test]
    fn variables_need_a_name() {
        assert_eq!(
            parse_variable("URL=a=b").unwrap(),
            ("URL".to_string(), "a=b".to_string())
        );
        assert!(parse_variable("=value").is_err());
        assert!(parse_variable("NAME").is_err());
    }
}
