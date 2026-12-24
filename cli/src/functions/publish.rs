use super::api::FunctionApi;
use crate::display;
use reqwest::Method;
use serde_json::json;

pub async fn run(
    resource_group: &str,
    function: &str,
    hostname: &str,
    gateway: &str,
    login: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let api = FunctionApi::connect()?;
    let id = api.resolve(resource_group, function).await?;
    let body = json!({
        "hostname": hostname,
        "gateway_id": gateway,
        "function_id": id,
        "tls": true,
        "auth_required": login,
    });
    let url = format!("{}/ingress", api.group_url(resource_group));
    api.send(Method::POST, &url, Some(&body), "publishing function...")
        .await?;
    display::success(&format!("{} answers at https://{}", function, hostname));
    display::info("remove the address with: csfx ingress delete");
    Ok(())
}
