use super::api::{short_time, FunctionApi};
use super::invocations::RequestArgs;
use crate::display::{self, Table};
use clap::Subcommand;
use reqwest::Method;
use serde::Deserialize;
use serde_json::json;

#[derive(Subcommand)]
pub enum ScheduleCommands {
    List {
        resource_group: String,
        function: String,
    },
    #[command(about = "Call the function at fixed times in UTC")]
    Add {
        resource_group: String,
        function: String,
        #[arg(help = "Cron expression, e.g. \"0 6 * * 1-5\"")]
        expression: String,
        #[command(flatten)]
        request: RequestArgs,
    },
    Delete {
        resource_group: String,
        function: String,
        id: String,
    },
}

#[derive(Deserialize)]
struct Schedule {
    id: String,
    expression: String,
    enabled: bool,
    method: String,
    path: String,
    next_run_at: Option<String>,
}

pub async fn run(cmd: ScheduleCommands) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        ScheduleCommands::List {
            resource_group,
            function,
        } => list(&resource_group, &function).await,
        ScheduleCommands::Add {
            resource_group,
            function,
            expression,
            request,
        } => add(&resource_group, &function, &expression, &request).await,
        ScheduleCommands::Delete {
            resource_group,
            function,
            id,
        } => delete(&resource_group, &function, &id).await,
    }
}

async fn list(resource_group: &str, function: &str) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let url = api.function_url(resource_group, function).await?;
    let schedules: Vec<Schedule> = api
        .get(&format!("{}/schedules", url), "fetching schedules...")
        .await?;

    display::section("Schedules");
    if schedules.is_empty() {
        display::info("no schedules found");
        return Ok(());
    }
    let mut table = Table::new(vec!["ID", "SCHEDULE", "STATE", "REQUEST", "NEXT RUN (UTC)"]);
    for schedule in schedules {
        table.add_row(vec![
            schedule.id,
            schedule.expression,
            if schedule.enabled { "active" } else { "paused" }.to_string(),
            format!("{} {}", schedule.method, schedule.path),
            schedule
                .next_run_at
                .map_or_else(|| "-".to_string(), |time| short_time(&time)),
        ]);
    }
    table.print();
    Ok(())
}

async fn add(
    resource_group: &str,
    function: &str,
    expression: &str,
    request: &RequestArgs,
) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let url = api.function_url(resource_group, function).await?;
    let mut body = request.body();
    body["expression"] = json!(expression);
    let created = api
        .send(
            Method::POST,
            &format!("{}/schedules", url),
            Some(&body),
            "creating schedule...",
        )
        .await?;
    let schedule: Schedule = serde_json::from_value(created)?;
    let next = schedule.next_run_at.as_deref().map(short_time);
    display::success(&format!(
        "schedule {} created, next run {} UTC",
        schedule.id,
        next.as_deref().unwrap_or("-")
    ));
    Ok(())
}

async fn delete(
    resource_group: &str,
    function: &str,
    id: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let url = api.function_url(resource_group, function).await?;
    api.send(
        Method::DELETE,
        &format!("{}/schedules/{}", url, id),
        None,
        "deleting schedule...",
    )
    .await?;
    display::success(&format!("schedule {} deleted", id));
    Ok(())
}
