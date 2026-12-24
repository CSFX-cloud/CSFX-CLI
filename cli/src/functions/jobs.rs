use super::api::{short_time, FunctionApi};
use crate::display::{self, Table};
use clap::Subcommand;
use reqwest::Method;
use serde::Deserialize;

#[derive(Subcommand)]
pub enum JobCommands {
    #[command(about = "List waiting calls and calls that failed for good")]
    List {
        resource_group: String,
        function: String,
    },
    #[command(about = "Run a failed call again")]
    Retry {
        resource_group: String,
        function: String,
        id: String,
    },
    Delete {
        resource_group: String,
        function: String,
        id: String,
    },
}

#[derive(Deserialize)]
struct Job {
    id: String,
    source: String,
    status: String,
    attempts: i32,
    last_error: Option<String>,
    created_at: String,
}

pub async fn run(cmd: JobCommands) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        JobCommands::List {
            resource_group,
            function,
        } => list(&resource_group, &function).await,
        JobCommands::Retry {
            resource_group,
            function,
            id,
        } => {
            let path = format!("{}/retry", id);
            change(&resource_group, &function, Method::POST, &path).await?;
            display::success(&format!("job {} runs again", id));
            Ok(())
        }
        JobCommands::Delete {
            resource_group,
            function,
            id,
        } => {
            change(&resource_group, &function, Method::DELETE, &id).await?;
            display::success(&format!("job {} deleted", id));
            Ok(())
        }
    }
}

async fn list(resource_group: &str, function: &str) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let url = api.function_url(resource_group, function).await?;
    let jobs: Vec<Job> = api
        .get(&format!("{}/jobs", url), "fetching jobs...")
        .await?;

    display::section("Jobs");
    if jobs.is_empty() {
        display::info("the queue is empty");
        return Ok(());
    }
    let mut table = Table::new(vec![
        "ID",
        "STATUS",
        "SOURCE",
        "ATTEMPTS",
        "QUEUED (UTC)",
        "LAST ERROR",
    ]);
    for job in jobs {
        table.add_row(vec![
            job.id,
            job.status,
            job.source,
            job.attempts.to_string(),
            short_time(&job.created_at),
            job.last_error.unwrap_or_else(|| "-".to_string()),
        ]);
    }
    table.print();
    Ok(())
}

async fn change(
    resource_group: &str,
    function: &str,
    method: Method,
    path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let url = api.function_url(resource_group, function).await?;
    let url = format!("{}/jobs/{}", url, path);
    api.send(method, &url, None, "changing job...").await?;
    Ok(())
}
