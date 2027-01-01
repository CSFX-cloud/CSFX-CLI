use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::json;
use ssh_key::{HashAlg, PublicKey};
use uuid::Uuid;

use crate::display;
use crate::http::{auth, base_url, get_json, post_json};

const POLL_INTERVAL: Duration = Duration::from_secs(3);
const APPROVAL_NAMESPACE: &str = "csfx-ssh-certificate";
const DEFAULT_APPROVER_KEY: &str = ".ssh/id_ed25519_sk";

#[derive(Deserialize)]
struct CertificateRequest {
    id: Uuid,
    agent_id: Uuid,
    requester_id: Uuid,
    status: String,
    principal: String,
    public_key: String,
    certificate: Option<String>,
    approval_expires_at: DateTime<Utc>,
}

impl CertificateRequest {
    fn statement(&self) -> String {
        format!(
            "{APPROVAL_NAMESPACE}\nrequest={}\nrequester={}\nnode={}\npublic_key={}\nexpires={}\n",
            self.id,
            self.requester_id,
            self.agent_id,
            self.public_key,
            self.approval_expires_at.timestamp()
        )
    }
}

fn fingerprint(public_key: &str) -> Result<String, ssh_key::Error> {
    let key = PublicKey::from_openssh(public_key)?;
    Ok(key.fingerprint(HashAlg::Sha256).to_string())
}

fn ensure_expected_key(public_key: &str, expected: &str) -> Result<(), Box<dyn std::error::Error>> {
    let actual = fingerprint(public_key)?;
    if actual != expected {
        return Err(format!(
            "the server shows key {}, but the requester sent {}, refusing to approve",
            actual, expected
        )
        .into());
    }
    Ok(())
}

fn default_approver_key() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let home = dirs::home_dir().ok_or("home directory not found, pass --key")?;
    Ok(home.join(DEFAULT_APPROVER_KEY))
}

fn sign_statement(key: &Path, statement: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut child = Command::new("ssh-keygen")
        .args(["-Y", "sign", "-n", APPROVAL_NAMESPACE, "-f"])
        .arg(key)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to launch ssh-keygen: {}", e))?;
    child
        .stdin
        .take()
        .ok_or("ssh-keygen accepts no input")?
        .write_all(statement.as_bytes())?;
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(format!("ssh-keygen could not sign with {}", key.display()).into());
    }
    Ok(String::from_utf8(output.stdout)?)
}

async fn fetch(
    client: &reqwest::Client,
    base: &str,
    token: &str,
    id: Uuid,
) -> Result<CertificateRequest, Box<dyn std::error::Error>> {
    let url = format!("{}/ssh/certificates/{}", base, id);
    Ok(serde_json::from_value(
        get_json(client, &url, token).await?,
    )?)
}

pub async fn obtain(
    client: &reqwest::Client,
    base: &str,
    token: &str,
    agent_id: Uuid,
    public_key: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let url = format!("{}/ssh/certificates", base);
    let body = json!({ "agent_id": agent_id, "public_key": public_key });
    let mut request: CertificateRequest =
        serde_json::from_value(post_json(client, &url, token, &body).await?)?;
    if request.status == "pending" {
        display::info(&format!(
            "waiting up to 10 minutes for an approval (Ctrl-C to cancel), send this command to the approver yourself: csfx ssh approve {} --fingerprint {}",
            request.id,
            fingerprint(public_key)?
        ));
    }
    loop {
        match (request.status.as_str(), request.certificate.take()) {
            ("issued", Some(certificate)) => return Ok(certificate),
            ("pending", _) => tokio::time::sleep(POLL_INTERVAL).await,
            (status, _) => return Err(format!("ssh certificate request {}", status).into()),
        }
        request = fetch(client, base, token, request.id).await?;
    }
}

pub async fn approve(
    id: Uuid,
    expected_fingerprint: &str,
    key: Option<PathBuf>,
) -> Result<(), Box<dyn std::error::Error>> {
    let (client, server, token) = auth()?;
    let base = base_url(&server);
    let pending = fetch(&client, &base, &token, id).await?;
    display::kv("Requester", &pending.requester_id.to_string());
    display::kv("Principal", &pending.principal);
    display::kv("Public key", &pending.public_key);
    ensure_expected_key(&pending.public_key, expected_fingerprint)?;
    let key = key.map_or_else(default_approver_key, Ok)?;
    display::info("the key matches the requester, touch your hardware key to approve");
    let signature = sign_statement(&key, &pending.statement())?;
    let url = format!("{}/ssh/certificates/{}/approve", base, id);
    let request: CertificateRequest = serde_json::from_value(
        post_json(&client, &url, &token, &json!({ "signature": signature })).await?,
    )?;
    display::success(&format!(
        "approved ssh certificate request {} for {}",
        request.id, request.principal
    ));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> CertificateRequest {
        serde_json::from_value(json!({
            "id": "00000000-0000-0000-0000-000000000001",
            "requester_id": "00000000-0000-0000-0000-000000000002",
            "agent_id": "00000000-0000-0000-0000-000000000003",
            "status": "pending",
            "principal": "node-00000000-0000-0000-0000-000000000003",
            "public_key": "ssh-ed25519 AAAA",
            "certificate": null,
            "approval_expires_at": "2030-03-17T17:46:40.999Z",
        }))
        .unwrap()
    }

    #[test]
    fn the_statement_matches_the_one_the_registry_verifies() {
        assert_eq!(
            request().statement(),
            "csfx-ssh-certificate\n\
             request=00000000-0000-0000-0000-000000000001\n\
             requester=00000000-0000-0000-0000-000000000002\n\
             node=00000000-0000-0000-0000-000000000003\n\
             public_key=ssh-ed25519 AAAA\n\
             expires=1900000000\n"
        );
    }

    #[test]
    fn only_the_key_named_by_the_requester_is_approved() {
        let key =
            "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIAcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcH";
        let expected = fingerprint(key).unwrap();
        assert!(expected.starts_with("SHA256:"));
        assert!(ensure_expected_key(key, &expected).is_ok());
        assert!(ensure_expected_key(key, "SHA256:other").is_err());
    }

    #[test]
    fn statements_are_signed_by_ssh_keygen() {
        let directory = tempfile::TempDir::new().unwrap();
        let key = directory.path().join("key");
        let created = Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-f"])
            .arg(&key)
            .status()
            .unwrap();
        assert!(created.success());
        let signature = sign_statement(&key, &request().statement()).unwrap();
        assert!(signature.starts_with("-----BEGIN SSH SIGNATURE-----"));
        assert!(sign_statement(&directory.path().join("absent"), "statement").is_err());
    }
}
