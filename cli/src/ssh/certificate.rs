use std::time::Duration;

use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::display;
use crate::http::{auth, base_url, get_json, post_json};

const POLL_INTERVAL: Duration = Duration::from_secs(3);

#[derive(Deserialize)]
struct CertificateRequest {
    id: Uuid,
    requester_id: Uuid,
    status: String,
    principal: String,
    public_key: String,
    certificate: Option<String>,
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
            "waiting up to 10 minutes for a second admin to approve (Ctrl-C to cancel), they run: csfx ssh approve {}",
            request.id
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

pub async fn approve(id: Uuid) -> Result<(), Box<dyn std::error::Error>> {
    let (client, server, token) = auth()?;
    let base = base_url(&server);
    let pending = fetch(&client, &base, &token, id).await?;
    display::kv("Requester", &pending.requester_id.to_string());
    display::kv("Principal", &pending.principal);
    display::kv("Public key", &pending.public_key);
    let url = format!("{}/ssh/certificates/{}/approve", base, id);
    let request: CertificateRequest =
        serde_json::from_value(post_json(&client, &url, &token, &json!({})).await?)?;
    display::success(&format!(
        "approved ssh certificate request {} for {}",
        request.id, request.principal
    ));
    Ok(())
}
