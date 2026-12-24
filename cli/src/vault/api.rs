use crate::http::{auth, base_url, resolve_id};
use reqwest::Client;

pub struct VaultApi {
    pub client: Client,
    pub token: String,
    server: String,
    root: String,
}

impl VaultApi {
    pub fn connect() -> Result<Self, Box<dyn std::error::Error>> {
        let (client, server, token) = auth()?;
        Ok(Self {
            client,
            token,
            root: base_url(&server),
            server,
        })
    }

    pub fn server(&self) -> &str {
        &self.server
    }

    pub fn groups_url(&self, resource_group: &str) -> String {
        format!("{}/resource-groups/{}/vaults", self.root, resource_group)
    }

    pub fn vault_url(&self, resource_group: &str, vault_id: &str) -> String {
        format!("{}/{}", self.groups_url(resource_group), vault_id)
    }

    pub async fn resolve(
        &self,
        resource_group: &str,
        vault: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let listed = self.groups_url(resource_group);
        resolve_id(&self.client, &listed, &self.token, "vault", vault).await
    }
}
