mod api;
mod invocations;
mod jobs;
mod publish;
mod quota;
mod schedules;
mod settings;
mod versions;

use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum FunctionCommands {
    List {
        resource_group: String,
    },
    Get {
        resource_group: String,
        function: String,
    },
    #[command(about = "Create a function, the code follows with deploy")]
    Create {
        resource_group: String,
        name: String,
        #[arg(long, value_parser = ["nodejs", "python", "image"])]
        runtime: String,
        #[command(flatten)]
        settings: settings::SettingsArgs,
    },
    #[command(about = "Change settings, everything not mentioned stays as it is")]
    Update {
        resource_group: String,
        function: String,
        #[command(flatten)]
        settings: settings::SettingsArgs,
        #[arg(long = "unset-env", value_name = "KEY")]
        unset_env: Vec<String>,
    },
    Delete {
        resource_group: String,
        function: String,
    },
    #[command(about = "Upload a zip archive or set an image as the new version")]
    Deploy {
        resource_group: String,
        function: String,
        #[arg(required_unless_present = "image", conflicts_with = "image")]
        archive: Option<PathBuf>,
        #[arg(long, help = "Image for functions with the image runtime")]
        image: Option<String>,
    },
    Versions {
        resource_group: String,
        function: String,
    },
    #[command(about = "Make an earlier version active again")]
    Promote {
        resource_group: String,
        function: String,
        version: i32,
    },
    #[command(about = "Publish a function under a hostname through a gateway")]
    Publish {
        resource_group: String,
        function: String,
        hostname: String,
        #[arg(long, help = "Id of the gateway that serves the hostname")]
        gateway: String,
        #[arg(long, help = "Only let signed-in CSFX users call it")]
        login: bool,
    },
    Invoke {
        resource_group: String,
        function: String,
        #[command(flatten)]
        request: invocations::RequestArgs,
        #[arg(long, help = "Queue the call and retry it when it fails")]
        queue: bool,
    },
    #[command(about = "Show recent calls with their log output")]
    Logs {
        resource_group: String,
        function: String,
        #[arg(long, help = "Only calls that failed")]
        failed: bool,
        #[arg(long, default_value_t = 20)]
        limit: u64,
    },
    Metrics {
        resource_group: String,
        function: String,
        #[arg(long, default_value_t = 24, value_parser = clap::value_parser!(u32).range(1..=168))]
        hours: u32,
    },
    #[command(subcommand, about = "Call a function at fixed times")]
    Schedules(schedules::ScheduleCommands),
    #[command(subcommand, about = "Queued and failed calls")]
    Jobs(jobs::JobCommands),
    #[command(about = "Show or change the limits of a resource group")]
    Quota {
        resource_group: String,
        #[arg(long)]
        max_functions: Option<i32>,
        #[arg(long)]
        max_memory_gib: Option<i64>,
    },
}

pub async fn run(cmd: FunctionCommands) -> Result<(), Box<dyn std::error::Error>> {
    use FunctionCommands::*;
    match cmd {
        List { resource_group } => settings::list(&resource_group).await,
        Get {
            resource_group,
            function,
        } => settings::get(&resource_group, &function).await,
        Create {
            resource_group,
            name,
            runtime,
            settings,
        } => settings::create(&resource_group, &name, &runtime, settings).await,
        Update {
            resource_group,
            function,
            settings,
            unset_env,
        } => settings::update(&resource_group, &function, settings, &unset_env).await,
        Delete {
            resource_group,
            function,
        } => settings::delete(&resource_group, &function).await,
        Deploy {
            resource_group,
            function,
            archive,
            image,
        } => versions::deploy(&resource_group, &function, archive, image).await,
        Versions {
            resource_group,
            function,
        } => versions::list(&resource_group, &function).await,
        Promote {
            resource_group,
            function,
            version,
        } => versions::promote(&resource_group, &function, version).await,
        Publish {
            resource_group,
            function,
            hostname,
            gateway,
            login,
        } => publish::run(&resource_group, &function, &hostname, &gateway, login).await,
        Invoke {
            resource_group,
            function,
            request,
            queue,
        } => invocations::invoke(&resource_group, &function, &request, queue).await,
        Logs {
            resource_group,
            function,
            failed,
            limit,
        } => invocations::logs(&resource_group, &function, failed, limit).await,
        Metrics {
            resource_group,
            function,
            hours,
        } => invocations::metrics(&resource_group, &function, hours).await,
        Schedules(cmd) => schedules::run(cmd).await,
        Jobs(cmd) => jobs::run(cmd).await,
        Quota {
            resource_group,
            max_functions,
            max_memory_gib,
        } => quota::run(&resource_group, max_functions, max_memory_gib).await,
    }
}
