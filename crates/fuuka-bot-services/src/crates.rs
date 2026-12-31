use bytes::Bytes;
use http_body_util::BodyExt as _;
use serde::Deserialize;
use tower::{BoxError, Service as _, ServiceExt as _};

use crate::{BoxBody, Error, HttpService};

#[derive(Deserialize, Debug, Clone)]
#[allow(missing_docs)]
pub struct CrateMetadata {
    #[serde(rename = "crate")]
    pub crate_info: CrateInfo,
    pub versions: Option<Vec<CrateVersion>>,
}

#[derive(Deserialize, Debug, Clone)]
#[allow(missing_docs)]
pub struct CrateInfo {
    pub description: Option<String>,
    pub name: String,
    pub max_stable_version: String,
    pub default_version: Option<String>,
    pub downloads: u64,
    pub documentation: Option<String>,
    pub homepage: Option<String>,
    pub repository: Option<String>,
    pub num_versions: u32,
    pub recent_downloads: Option<u64>,
    pub yanked: bool,
}

#[derive(Deserialize, Debug, Clone)]
#[allow(missing_docs)]
pub struct CrateVersion {
    #[serde(rename = "crate")]
    pub crate_name: String,
    pub description: Option<String>,
    pub documentation: Option<String>,
    pub downloads: u32,
    pub edition: Option<String>,
    pub homepage: Option<String>,
    pub license: Option<String>,
    pub num: String,
    pub rust_version: Option<String>,
    pub yanked: bool,
    pub yank_message: Option<String>,
    pub repository: Option<String>,
}

#[derive(Clone)]
pub struct CratesClient {
    base_url: http::Uri,
    service: HttpService,
}

impl CratesClient {
    pub fn new<S>(service: S, base_url: http::Uri) -> Self
    where
        S: tower::Service<http::Request<BoxBody>, Response = http::Response<BoxBody>>
            + Send
            + 'static,
        S::Future: Send + 'static,
        S::Error: Into<BoxError>,
    {
        let service = HttpService::new(service);

        Self { service, base_url }
    }

    pub async fn crate_info(&self, name: String) -> crate::Result<CrateMetadata> {
        let builder = http::uri::Builder::from(self.base_url.clone());
        let uri = builder
            .path_and_query(format!("/api/v1/crates/{name}"))
            .build()
            .map_err(Error::Http)?;

        let request = http::Request::builder()
            .method("GET")
            .uri(uri)
            .body(
                http_body_util::Empty::<Bytes>::new()
                    .map_err(|_| unreachable!())
                    .boxed(),
            )
            .map_err(Error::Http)?;
        let mut service = self.service.clone();
        let response = service
            .inner
            .ready()
            .await
            .map_err(Error::Service)?
            .call(request)
            .await
            .map_err(Error::Service)?;

        let body = response.into_body();
        let bytes = body.collect().await?.to_bytes();
        let json = String::from_utf8(bytes.to_vec()).map_err(Error::InvalidUtf8)?;
        let de = &mut serde_json::Deserializer::from_str(&json);

        let response: InnerResponse = serde_path_to_error::deserialize(de).map_err(Error::Json)?;

        if response.errors.is_empty() {
            let response = response.inner.unwrap();
            Ok(serde_path_to_error::deserialize(response).map_err(Error::Json)?)
        } else {
            Err(Error::Other(
                ServerError(response.errors[0].detail.clone()).into(),
            ))
        }
    }
}

#[derive(Deserialize)]
struct Detail {
    detail: String,
}

#[derive(Deserialize)]
struct InnerResponse {
    #[serde(default)]
    errors: Vec<Detail>,
    #[serde(flatten)]
    inner: Option<serde_json::Value>,
}

#[derive(thiserror::Error, Debug)]
#[error("{0}")]
struct ServerError(String);
