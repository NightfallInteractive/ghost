use std::{net::IpAddr, time::Duration};

use reqwest::{Client, Url, header, redirect::Policy};
use serde::{Deserialize, de::DeserializeOwned};

use crate::Error;

pub const OFFICIAL_BASE_URL: &str = "https://api.getghost.org";
pub const SUPPORTED_API_VERSION: u32 = 1;
const MAX_RESPONSE_BYTES: usize = 16 * 1024;

#[derive(Clone)]
pub struct HostedClient {
    client: Client,
    base_url: Url,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub api_version: u32,
    pub status: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub api_version: u32,
    pub capabilities: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Response<T> {
    pub data: T,
    #[serde(rename = "requestId")]
    pub request_id: String,
}

impl HostedClient {
    /// Constructs a client without contacting the service.
    pub fn official() -> Result<Self, Error> {
        Self::new(OFFICIAL_BASE_URL)
    }

    /// Custom providers use HTTPS. Explicit HTTP endpoints may use a
    /// loopback IP for local testing.
    pub fn new(base_url: &str) -> Result<Self, Error> {
        let base_url = Url::parse(base_url).map_err(|_| Error::InvalidBaseUrl)?;
        let loopback = base_url
            .host_str()
            .and_then(|host| host.trim_matches(['[', ']']).parse::<IpAddr>().ok())
            .is_some_and(|ip| ip.is_loopback());
        if base_url.host().is_none()
            || !base_url.username().is_empty()
            || base_url.password().is_some()
            || base_url.query().is_some()
            || base_url.fragment().is_some()
            || !(base_url.scheme() == "https" || (base_url.scheme() == "http" && loopback))
        {
            return Err(Error::InvalidBaseUrl);
        }

        // Redirects and environment proxies must not change the provider or
        // send local-development HTTP traffic outside the device.
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(2))
            .timeout(Duration::from_secs(5))
            .redirect(Policy::none())
            .no_proxy()
            .build()
            .map_err(|_| Error::ClientInitialization)?;

        Ok(Self { client, base_url })
    }

    pub async fn status(&self) -> Result<Response<Status>, Error> {
        let response: Response<Status> = self.get("status").await?;
        check_version(response.data.api_version)?;
        if response.data.status != "ready" {
            return Err(Error::Unavailable);
        }
        Ok(response)
    }

    pub async fn capabilities(&self) -> Result<Response<Capabilities>, Error> {
        let response: Response<Capabilities> = self.get("capabilities").await?;
        check_version(response.data.api_version)?;
        Ok(response)
    }

    async fn get<T: DeserializeOwned>(&self, endpoint: &str) -> Result<Response<T>, Error> {
        let mut url = self.base_url.clone();
        url.path_segments_mut()
            .map_err(|_| Error::InvalidBaseUrl)?
            .pop_if_empty()
            .extend(["v1", endpoint]);
        let mut response = self
            .client
            .get(url)
            .header(header::ACCEPT, "application/json")
            .send()
            .await
            .map_err(Error::transport)?;

        let status = response.status();
        if !status.is_success() {
            return Err(Error::Http {
                status: status.as_u16(),
            });
        }
        let media_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(';').next());
        if !media_type.is_some_and(|value| value.trim().eq_ignore_ascii_case("application/json")) {
            return Err(Error::InvalidResponse);
        }
        if response
            .content_length()
            .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
        {
            return Err(Error::ResponseTooLarge);
        }

        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(Error::transport)? {
            if chunk.len() > MAX_RESPONSE_BYTES - body.len() {
                return Err(Error::ResponseTooLarge);
            }
            body.extend_from_slice(&chunk);
        }
        serde_json::from_slice(&body).map_err(|_| Error::InvalidResponse)
    }
}

fn check_version(found: u32) -> Result<(), Error> {
    if found == SUPPORTED_API_VERSION {
        Ok(())
    } else {
        Err(Error::UnsupportedVersion { found })
    }
}
