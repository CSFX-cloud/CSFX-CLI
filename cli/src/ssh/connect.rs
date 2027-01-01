use crate::display;
use crate::http::{auth, base_url, get_json};
use crate::ssh::{access, certificate, sudo_agent::SudoAgent};
use serde::Deserialize;
use ssh_key::{Algorithm, LineEnding, PrivateKey};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;
use uuid::Uuid;

#[derive(Deserialize)]
struct AgentInfo {
    id: Uuid,
    name: String,
    hostname: String,
    ip_address: Option<String>,
    status: String,
    ssh_host_key: Option<String>,
}

struct Target {
    agent_id: Uuid,
    address: String,
    host_key: String,
}

struct Identity {
    private_key: PathBuf,
    public_key: String,
}

const SSH_LOGIN_USER: &str = "csfx";
const DEFAULT_SSH_PORT: u16 = 22;

pub async fn run(
    node: String,
    port: u16,
    identity: Option<PathBuf>,
    sudo_key: Option<PathBuf>,
) -> Result<(), Box<dyn std::error::Error>> {
    let (client, server, token) = auth()?;
    let base = base_url(&server);

    if !access::fetch(&client, &base, &token).await?.effective {
        return Err("ssh access is disabled, enable it with: csfx ssh enable".into());
    }

    let target = resolve_node(&client, &base, &token, &node).await?;
    let tempdir = TempDir::new()?;
    let known_hosts_path = tempdir.path().join("known_hosts");
    std::fs::write(
        &known_hosts_path,
        known_hosts_line(&target.address, port, &target.host_key)?,
    )?;
    let identity = match identity {
        Some(private_key) => existing_identity(private_key)?,
        None => session_identity(tempdir.path())?,
    };

    let signed = certificate::obtain(
        &client,
        &base,
        &token,
        target.agent_id,
        &identity.public_key,
    )
    .await?;
    let certificate_path = tempdir.path().join("id-cert.pub");
    std::fs::write(&certificate_path, format!("{}\n", signed.trim()))?;

    let sudo_agent = sudo_key
        .map(|key| SudoAgent::start(tempdir.path(), &key))
        .transpose()?;

    display::success(&format!(
        "connecting to {} ({}@{}:{})",
        node, SSH_LOGIN_USER, target.address, port
    ));
    let ssh_status = ssh_command(
        &target,
        port,
        &identity,
        &certificate_path,
        &known_hosts_path,
        sudo_agent.as_ref(),
    )
    .status();
    match ssh_status {
        Ok(status) if !status.success() => {
            if let Some(code) = status.code() {
                display::error(&format!("ssh exited with code {}", code));
            }
        }
        Err(e) => display::error(&format!("failed to launch ssh: {}", e)),
        _ => {}
    }
    Ok(())
}

fn existing_identity(private_key: PathBuf) -> Result<Identity, Box<dyn std::error::Error>> {
    let mut public_path = private_key.clone().into_os_string();
    public_path.push(".pub");
    let public_key = std::fs::read_to_string(&public_path).map_err(|e| {
        format!(
            "cannot read {}: {}",
            PathBuf::from(&public_path).display(),
            e
        )
    })?;
    Ok(Identity {
        private_key,
        public_key: public_key.trim().to_string(),
    })
}

fn session_identity(directory: &Path) -> Result<Identity, Box<dyn std::error::Error>> {
    let private_key_path = directory.join("id_ed25519");
    let private_key = PrivateKey::random(&mut rand::rngs::OsRng, Algorithm::Ed25519)?;
    private_key.write_openssh_file(&private_key_path, LineEnding::LF)?;
    std::fs::set_permissions(&private_key_path, std::fs::Permissions::from_mode(0o600))?;
    Ok(Identity {
        private_key: private_key_path,
        public_key: private_key.public_key().to_openssh()?,
    })
}

fn ssh_command(
    target: &Target,
    port: u16,
    identity: &Identity,
    certificate_path: &Path,
    known_hosts_path: &Path,
    sudo_agent: Option<&SudoAgent>,
) -> Command {
    let mut command = Command::new("ssh");
    command
        .arg("-i")
        .arg(&identity.private_key)
        .arg("-p")
        .arg(port.to_string())
        .args(["-o", "IdentitiesOnly=yes"])
        .arg("-o")
        .arg(format!("CertificateFile={}", certificate_path.display()))
        .args(["-o", "StrictHostKeyChecking=yes"])
        .arg("-o")
        .arg(format!("UserKnownHostsFile={}", known_hosts_path.display()))
        .args(["-o", "GlobalKnownHostsFile=/dev/null"])
        .args(["-o", "HostKeyAlgorithms=ssh-ed25519"])
        .args(["-o", "LogLevel=ERROR"]);
    if let Some(agent) = sudo_agent {
        command
            .args(["-o", "ForwardAgent=yes"])
            .env("SSH_AUTH_SOCK", &agent.socket);
    }
    command.arg(format!("{}@{}", SSH_LOGIN_USER, target.address));
    command
}

async fn resolve_node(
    client: &reqwest::Client,
    base: &str,
    token: &str,
    node: &str,
) -> Result<Target, Box<dyn std::error::Error>> {
    let pb = display::spinner("resolving node...");

    let agent = if Uuid::parse_str(node).is_ok() {
        let url = format!("{}/agents/{}", base, node);
        let data = get_json(client, &url, token).await;
        pb.finish_and_clear();
        let data = data?;
        serde_json::from_value::<AgentInfo>(data)?
    } else {
        let url = format!("{}/agents", base);
        let data = get_json(client, &url, token).await;
        pb.finish_and_clear();
        let data = data?;
        let agents: Vec<AgentInfo> = serde_json::from_value(data)?;
        agents
            .into_iter()
            .find(|a| a.name == node || a.hostname == node)
            .ok_or_else(|| format!("node '{}' not found", node))?
    };

    if agent.status != "online" {
        display::warn(&format!(
            "node status is '{}', attempting connection anyway",
            agent.status
        ));
    }

    let host_key = agent
        .ssh_host_key
        .filter(|key| !key.is_empty())
        .ok_or("node has not reported an ssh host key, refusing to connect")?;
    let address = agent
        .ip_address
        .filter(|ip| !ip.is_empty())
        .unwrap_or_else(|| agent.hostname.clone());
    Ok(Target {
        agent_id: agent.id,
        address,
        host_key,
    })
}

fn known_hosts_line(
    host: &str,
    port: u16,
    key: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut fields = key.split_whitespace();
    let (Some(key_type), Some(body), None) = (fields.next(), fields.next(), fields.next()) else {
        return Err("node reported a malformed ssh host key".into());
    };
    if key_type != "ssh-ed25519" || host.chars().any(|c| c.is_whitespace() || c == ',') {
        return Err("node reported an unsupported ssh host key".into());
    }
    let pattern = if port == DEFAULT_SSH_PORT {
        host.to_string()
    } else {
        format!("[{}]:{}", host, port)
    };
    Ok(format!("{} {} {}\n", pattern, key_type, body))
}

#[cfg(test)]
mod tests {
    use super::known_hosts_line;

    #[test]
    fn known_hosts_pin_the_reported_key_to_the_address() {
        assert_eq!(
            known_hosts_line("10.0.0.5", 22, "ssh-ed25519 AAAAC3").unwrap(),
            "10.0.0.5 ssh-ed25519 AAAAC3\n"
        );
        assert_eq!(
            known_hosts_line("10.0.0.5", 2222, "ssh-ed25519 AAAAC3").unwrap(),
            "[10.0.0.5]:2222 ssh-ed25519 AAAAC3\n"
        );
    }

    #[test]
    fn malformed_or_unsupported_keys_and_hosts_are_refused() {
        for key in [
            "",
            "ssh-ed25519",
            "ssh-rsa AAAA",
            "ssh-ed25519 AAAA extra",
            "ssh-ed25519 AAAA\n@revoked * ssh-ed25519 BBBB",
        ] {
            assert!(known_hosts_line("10.0.0.5", 22, key).is_err(), "{key:?}");
        }
        assert!(known_hosts_line("a b", 22, "ssh-ed25519 AAAA").is_err());
        assert!(known_hosts_line("a,b", 22, "ssh-ed25519 AAAA").is_err());
    }
}
