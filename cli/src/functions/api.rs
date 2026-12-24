use crate::display;
use crate::http::{auth, base_url, get_json, request_json, resolve_id};
use reqwest::{Client, Method};
use serde::de::DeserializeOwned;
use serde_json::Value;

pub struct FunctionApi {
    client: Client,
    token: String,
    root: String,
}

impl FunctionApi {
    pub fn connect() -> Result<Self, Box<dyn std::error::Error>> {
        let (client, server, token) = auth()?;
        Ok(Self {
            client,
            token,
            root: base_url(&server),
        })
    }

    pub fn group_url(&self, resource_group: &str) -> String {
        format!("{}/resource-groups/{}", self.root, resource_group)
    }

    pub fn functions_url(&self, resource_group: &str) -> String {
        format!("{}/functions", self.group_url(resource_group))
    }

    pub async fn resolve(
        &self,
        resource_group: &str,
        function: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let listed = self.functions_url(resource_group);
        resolve_id(&self.client, &listed, &self.token, "function", function).await
    }

    pub async fn function_url(
        &self,
        resource_group: &str,
        function: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let id = self.resolve(resource_group, function).await?;
        Ok(format!("{}/{}", self.functions_url(resource_group), id))
    }

    pub async fn get<T: DeserializeOwned>(
        &self,
        url: &str,
        activity: &str,
    ) -> Result<T, Box<dyn std::error::Error>> {
        let pb = display::spinner(activity);
        let data = get_json(&self.client, url, &self.token).await;
        pb.finish_and_clear();
        Ok(serde_json::from_value(data?)?)
    }

    pub async fn send(
        &self,
        method: Method,
        url: &str,
        body: Option<&Value>,
        activity: &str,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        let pb = display::spinner(activity);
        let reply = request_json(&self.client, method, url, &self.token, body).await;
        pb.finish_and_clear();
        reply
    }
}

pub fn short_time(timestamp: &str) -> String {
    timestamp
        .chars()
        .take(19)
        .collect::<String>()
        .replace('T', " ")
}
