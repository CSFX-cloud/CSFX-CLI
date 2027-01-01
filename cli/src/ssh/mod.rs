pub mod access;
pub mod certificate;
pub mod connect;
mod sudo_agent;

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
        #[arg(
            long,
            help = "Hardware key registered for sudo on the nodes, forwarded alone for this session"
        )]
        sudo_key: Option<PathBuf>,
    },
    #[command(about = "Approve a pending SSH certificate request with a registered hardware key")]
    Approve {
        #[arg(help = "Certificate request id")]
        id: Uuid,
        #[arg(
            long,
            short,
            help = "Key fingerprint, received from the requester and not from the server"
        )]
        fingerprint: String,
        #[arg(
            long,
            short,
            help = "Hardware key registered as ssh approver (default: ~/.ssh/id_ed25519_sk)"
        )]
        key: Option<PathBuf>,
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
            sudo_key,
        } => connect::run(node, port, identity, sudo_key).await,
        SshCommands::Approve {
            id,
            fingerprint,
            key,
        } => certificate::approve(id, &fingerprint, key).await,
        SshCommands::Enable { hours, unlimited } => access::enable(hours, unlimited).await,
        SshCommands::Disable => access::disable().await,
        SshCommands::Status => access::status().await,
    }
}
