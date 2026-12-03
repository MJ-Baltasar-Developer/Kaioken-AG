use ag_explorer::IndexedSkill;
use serde::{Deserialize, Serialize};

pub mod github;
pub mod mcp_registry;
pub mod skills_sh;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

pub trait HttpFetcher: Send + Sync {
    fn get(&self, url: &str) -> crate::Result<HttpResponse>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceIngestionResult {
    pub skills: Vec<IndexedSkill>,
    pub used_fallback: bool,
    pub warning: Option<String>,
}

pub struct ReqwestFetcher {
    client: reqwest::Client,
    github_token: Option<String>,
}

impl ReqwestFetcher {
    pub fn new(github_token: Option<String>) -> crate::Result<Self> {
        let client = reqwest::Client::builder()
            .user_agent("ag-suite-indexer/0.1")
            .build()
            .map_err(|e| crate::IndexerError::Http {
                status: None,
                message: e.to_string(),
            })?;
        Ok(Self {
            client,
            github_token,
        })
    }
}

impl HttpFetcher for ReqwestFetcher {
    fn get(&self, url: &str) -> crate::Result<HttpResponse> {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| crate::IndexerError::Http {
                status: None,
                message: e.to_string(),
            })?;

        rt.block_on(async {
            let mut req = self.client.get(url);
            if url.contains("api.github.com") {
                req = req.header("Accept", "application/vnd.github+json");
                if let Some(tok) = &self.github_token {
                    req = req.bearer_auth(tok);
                }
            }
            let resp = req.send().await.map_err(|e| crate::IndexerError::Http {
                status: None,
                message: e.to_string(),
            })?;
            let status = resp.status().as_u16();
            let body = resp.text().await.map_err(|e| crate::IndexerError::Http {
                status: Some(status),
                message: e.to_string(),
            })?;
            Ok(HttpResponse { status, body })
        })
    }
}
