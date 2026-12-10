pub mod access;
pub mod certificate;
pub mod connect;

use std::path::PathBuf;

use clap::Subcommand;
use uuid::Uuid;

#[derive(Subcommand)]
pub enum SshCommands {
    #[command(about = "Open an SSH session to a cluster node")]
    Connect {
        #[arg(help = "Node name or UUID")]
        node: String,
        #[arg(long, short, help = "SSH port", default_value = "22")]
        port: u16,
        #[arg(
            long,
            short,
            help = "Private key to certify, e.g. a FIDO key (default: a fresh key for this session)"
        )]
        identity: Option<PathBuf>,
    },
    #[command(about = "Approve another admin's pending SSH certificate request")]
    Approve {
        #[arg(help = "Certificate request id")]
        id: Uuid,
    },
    #[command(about = "Allow SSH access to all cluster nodes")]
    Enable {
        #[arg(long, help = "Hours until access closes again (default 8)")]
        hours: Option<i64>,
        #[arg(
            long,
            conflicts_with = "hours",
            help = "Keep access open until disabled"
        )]
        unlimited: bool,
    },
    #[command(about = "Close SSH access on all cluster nodes")]
    Disable,
    #[command(about = "Show whether SSH access is open")]
    Status,
}

pub async fn run(cmd: SshCommands) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        SshCommands::Connect {
            node,
            port,
            identity,
        } => connect::run(node, port, identity).await,
        SshCommands::Approve { id } => certificate::approve(id).await,
        SshCommands::Enable { hours, unlimited } => access::enable(hours, unlimited).await,
        SshCommands::Disable => access::disable().await,
        SshCommands::Status => access::status().await,
    }
}
