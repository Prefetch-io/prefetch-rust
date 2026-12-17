//! Async Prefetch client. All methods return the complete JSON response.

use reqwest::{header::HeaderValue, redirect, Method, Url};
use serde_json::Value;
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid Prefetch input: {0}")]
    Invalid(&'static str),
    #[error(transparent)]
    Transport(#[from] reqwest::Error),
    #[error("Prefetch returned HTTP {status}: {message}")]
    Api {
        status: u16,
        message: String,
        body: Value,
    },
}

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    base: Url,
    key: HeaderValue,
}

impl Client {
    pub fn from_env() -> Result<Self, Error> {
        Self::new(&std::env::var("PREFETCH_API_KEY").unwrap_or_default())
    }

    pub fn new(key: &str) -> Result<Self, Error> {
        Self::with_options(key, "https://api.prefetch.io", Duration::from_secs(120))
    }

    pub fn with_options(key: &str, base_url: &str, timeout: Duration) -> Result<Self, Error> {
        if key.trim().is_empty() {
            return Err(Error::Invalid("missing PREFETCH_API_KEY"));
        }
        let mut key = HeaderValue::from_str(key.trim()).map_err(|_| Error::Invalid("API key"))?;
        key.set_sensitive(true);
        let base = Url::parse(base_url).map_err(|_| Error::Invalid("base URL"))?;
        if !matches!(base.scheme(), "http" | "https")
            || base.query().is_some()
            || base.fragment().is_some()
        {
            return Err(Error::Invalid("base URL"));
        }
        let http = reqwest::Client::builder()
            .timeout(timeout)
            .redirect(redirect::Policy::none())
            .build()?;
        Ok(Self { http, base, key })
    }

    async fn send(
        &self,
        method: Method,
        path: &[&str],
        params: Option<Value>,
    ) -> Result<Value, Error> {
        if path
            .iter()
            .any(|s| s.is_empty() || matches!(*s, "." | "..") || s.contains(['/', '\\']))
        {
            return Err(Error::Invalid("path segment"));
        }
        let mut url = self.base.clone();
        url.path_segments_mut()
            .map_err(|_| Error::Invalid("base URL"))?
            .pop_if_empty()
            .extend(path);
        let get = method == Method::GET;
        let mut request = self
            .http
            .request(method, url)
            .header("x-api-key", self.key.clone());
        if let Some(params) = params {
            let fields = params
                .as_object()
                .ok_or(Error::Invalid("expected a JSON object"))?;
            request = if get {
                request.query(fields)
            } else {
                request.json(&params)
            };
        }
        let response = request.send().await?;
        let status = response.status();
        let body: Value = serde_json::from_slice(&response.bytes().await?).unwrap_or(Value::Null);
        if !status.is_success() || !body.is_object() || body["success"] == false {
            return Err(Error::Api {
                status: status.as_u16(),
                message: body["error"]
                    .as_str()
                    .unwrap_or("unexpected response")
                    .into(),
                body,
            });
        }
        Ok(body)
    }

    pub async fn open_browser(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::POST, &["browser"], Some(params)).await
    }

    pub async fn list_browsers(&self) -> Result<Value, Error> {
        self.send(Method::GET, &["browser"], None).await
    }

    pub async fn get_browser(&self, id: &str) -> Result<Value, Error> {
        self.send(Method::GET, &["browser", id], None).await
    }

    pub async fn close_browser(&self, id: &str) -> Result<Value, Error> {
        self.send(Method::DELETE, &["browser", id], None).await
    }

    pub async fn browser_actions(&self, id: &str, params: Value) -> Result<Value, Error> {
        self.send(Method::POST, &["browser", id, "actions"], Some(params))
            .await
    }

    pub async fn brand(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::GET, &["brand"], Some(params)).await
    }

    pub async fn enrich(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::GET, &["enrich"], Some(params)).await
    }

    pub async fn classify(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::GET, &["classify"], Some(params)).await
    }

    pub async fn company(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::GET, &["company"], Some(params)).await
    }

    pub async fn screenshot(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::GET, &["screenshot"], Some(params)).await
    }

    pub async fn styleguide(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::GET, &["styleguide"], Some(params)).await
    }

    pub async fn resolve(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::GET, &["resolve"], Some(params)).await
    }

    pub async fn transaction(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::POST, &["transaction"], Some(params))
            .await
    }

    pub async fn scrape(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::POST, &["scrape"], Some(params)).await
    }

    pub async fn google_search(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::POST, &["scrape", "google", "search"], Some(params))
            .await
    }

    pub async fn amazon_search(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::POST, &["scrape", "amazon", "search"], Some(params))
            .await
    }

    pub async fn amazon_product(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::POST, &["scrape", "amazon", "product"], Some(params))
            .await
    }

    pub async fn map(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::GET, &["map"], Some(params)).await
    }

    pub async fn search(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::POST, &["search"], Some(params)).await
    }

    pub async fn answers(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::POST, &["answers"], Some(params)).await
    }

    pub async fn crawl(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::POST, &["crawl"], Some(params)).await
    }

    pub async fn crawl_status(&self, id: &str, params: Value) -> Result<Value, Error> {
        self.send(Method::GET, &["crawl", id], Some(params)).await
    }

    pub async fn cancel_crawl(&self, id: &str) -> Result<Value, Error> {
        self.send(Method::DELETE, &["crawl", id], None).await
    }

    pub async fn crawl_errors(&self, id: &str, params: Value) -> Result<Value, Error> {
        self.send(Method::GET, &["crawl", id, "errors"], Some(params))
            .await
    }

    pub async fn batch(&self, endpoint: &str, params: Value) -> Result<Value, Error> {
        self.send(Method::POST, &["batch", endpoint], Some(params))
            .await
    }

    pub async fn batch_status(
        &self,
        endpoint: &str,
        id: &str,
        params: Value,
    ) -> Result<Value, Error> {
        self.send(Method::GET, &["batch", endpoint, id], Some(params))
            .await
    }

    pub async fn cancel_batch(&self, endpoint: &str, id: &str) -> Result<Value, Error> {
        self.send(Method::DELETE, &["batch", endpoint, id], None)
            .await
    }

    pub async fn batch_errors(
        &self,
        endpoint: &str,
        id: &str,
        params: Value,
    ) -> Result<Value, Error> {
        self.send(
            Method::GET,
            &["batch", endpoint, id, "errors"],
            Some(params),
        )
        .await
    }

    pub async fn create_monitor(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::POST, &["monitor"], Some(params)).await
    }

    pub async fn list_monitors(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::GET, &["monitor"], Some(params)).await
    }

    pub async fn preview_monitor(&self, params: Value) -> Result<Value, Error> {
        self.send(Method::POST, &["monitor", "preview"], Some(params))
            .await
    }

    pub async fn get_monitor(&self, id: &str) -> Result<Value, Error> {
        self.send(Method::GET, &["monitor", id], None).await
    }

    pub async fn update_monitor(&self, id: &str, params: Value) -> Result<Value, Error> {
        self.send(Method::PATCH, &["monitor", id], Some(params))
            .await
    }

    pub async fn delete_monitor(&self, id: &str) -> Result<Value, Error> {
        self.send(Method::DELETE, &["monitor", id], None).await
    }

    pub async fn run_monitor(&self, id: &str) -> Result<Value, Error> {
        self.send(Method::POST, &["monitor", id, "run"], None).await
    }

    pub async fn monitor_checks(&self, id: &str, params: Value) -> Result<Value, Error> {
        self.send(Method::GET, &["monitor", id, "checks"], Some(params))
            .await
    }

    pub async fn monitor_check(
        &self,
        id: &str,
        check_id: &str,
        params: Value,
    ) -> Result<Value, Error> {
        self.send(
            Method::GET,
            &["monitor", id, "checks", check_id],
            Some(params),
        )
        .await
    }

    pub async fn logo_token(&self) -> Result<Value, Error> {
        self.send(Method::GET, &["logo", "token"], None).await
    }

    pub async fn rotate_logo_token(&self) -> Result<Value, Error> {
        self.send(Method::POST, &["logo", "token", "rotate"], None)
            .await
    }
}
