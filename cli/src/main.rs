mod buckets;
mod config;
mod connect;
mod display;
mod dns;
mod events;
mod export;
mod functions;
mod gateway;
mod groups;
mod http;
mod ingress;
mod networks;
mod nodes;
mod registry;
mod repl;
mod ssh;
mod system;
mod tenant;
mod tls;
mod user;
mod vault;
mod volumes;
mod workloads;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "csfx")]
#[command(about = "Cloud Service Foundry CLI")]
#[command(version)]
#[command(disable_help_subcommand = true)]
struct Cli {
    #[arg(long, global = true, help = "Skip TLS verification (unsafe)")]
    insecure: bool,
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Login,
    #[command(about = "Initialize a fresh cluster (first install only)")]
    Setup {
        #[arg(help = "Server URL, e.g. https://192.168.1.10:8000")]
        server: Option<String>,
    },
    Logout,
    Status,
    Token,
    #[command(subcommand, about = "Manage storage volumes")]
    Volumes(volumes::VolumeCommands),
    #[command(subcommand, about = "Manage S3 object storage buckets")]
    Buckets(buckets::BucketCommands),
    #[command(subcommand, about = "View registry and agents")]
    Registry(registry::RegistryCommands),
    #[command(subcommand, about = "View cluster nodes and metrics")]
    Nodes(nodes::NodeCommands),
    #[command(subcommand, about = "Manage workloads")]
    Workloads(workloads::WorkloadCommands),
    #[command(subcommand, about = "View failover and audit events")]
    Events(events::EventCommands),
    #[command(subcommand, about = "Manage ingress gateways of a resource group")]
    Gateway(gateway::GatewayCommands),
    #[command(
        subcommand,
        about = "Publish workloads under hostnames through a gateway"
    )]
    Ingress(ingress::IngressCommands),
    #[command(subcommand, about = "Platform DNS zone, manual records and CA trust")]
    Dns(dns::DnsCommands),
    #[command(subcommand, about = "Manage overlay networks")]
    Networks(networks::NetworkCommands),
    #[command(subcommand, about = "Manage tenant organization, users and roles")]
    Tenant(tenant::TenantCommands),
    #[command(subcommand, about = "Cluster-wide system statistics")]
    System(system::SystemCommands),
    #[command(subcommand, about = "Connect to cluster nodes via SSH")]
    Ssh(ssh::SshCommands),
    #[command(
        subcommand,
        about = "Manage key vaults, secrets and access of a resource group"
    )]
    Vault(vault::VaultCommands),
    #[command(
        subcommand,
        about = "Join the private network of a resource group over WireGuard"
    )]
    Connect(connect::ConnectCommands),
    #[command(
        subcommand,
        about = "Export and restore platform configuration and tenant data"
    )]
    Export(export::ExportCommands),
    #[command(subcommand, about = "Run code on demand in serverless functions")]
    Functions(functions::FunctionCommands),
    #[command(subcommand, about = "List resource groups")]
    Rg(groups::GroupCommands),
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    http::set_insecure(cli.insecure);

    match cli.command {
        None => {
            display::banner();
            repl::run().await?;
        }
        Some(Commands::Login) => user::login::login().await?,
        Some(Commands::Setup { server }) => user::setup::setup(server).await?,
        Some(Commands::Logout) => user::logout::logout().await?,
        Some(Commands::Status) => user::status::status().await?,
        Some(Commands::Token) => user::token::token().await?,
        Some(Commands::Volumes(cmd)) => volumes::run(cmd).await?,
        Some(Commands::Buckets(cmd)) => buckets::run(cmd).await?,
        Some(Commands::Registry(cmd)) => registry::run(cmd).await?,
        Some(Commands::Nodes(cmd)) => nodes::run(cmd).await?,
        Some(Commands::Workloads(cmd)) => workloads::run(cmd).await?,
        Some(Commands::Events(cmd)) => events::run(cmd).await?,
        Some(Commands::Gateway(cmd)) => gateway::run(cmd).await?,
        Some(Commands::Ingress(cmd)) => ingress::run(cmd).await?,
        Some(Commands::Dns(cmd)) => dns::run(cmd).await?,
        Some(Commands::Networks(cmd)) => networks::run(cmd).await?,
        Some(Commands::Tenant(cmd)) => tenant::run(cmd).await?,
        Some(Commands::System(cmd)) => system::run(cmd).await?,
        Some(Commands::Ssh(cmd)) => ssh::run(cmd).await?,
        Some(Commands::Vault(cmd)) => vault::run(cmd).await?,
        Some(Commands::Connect(cmd)) => connect::run(cmd).await?,
        Some(Commands::Export(cmd)) => export::run(cmd).await?,
        Some(Commands::Functions(cmd)) => functions::run(cmd).await?,
        Some(Commands::Rg(cmd)) => groups::run(cmd).await?,
    }

    Ok(())
}
