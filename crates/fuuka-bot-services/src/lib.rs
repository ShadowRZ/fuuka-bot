//! Services API for Fuuka Bot.
//!
//! This crate provices API interfaces to some services.

pub mod crates;
pub mod hitokoto;
pub mod pixiv;

use bytes::Bytes;
use futures_core::future::BoxFuture;
use tower::ServiceExt as _;
use tower::{BoxError, buffer::Buffer, util::BoxService};

type BoxBody = http_body_util::combinators::BoxBody<Bytes, crate::Error>;

pub type Result<T> = std::result::Result<T, crate::Error>;

/// HTTP service interface.
#[derive(Clone)]
pub struct HttpService {
    inner: Buffer<http::Request<BoxBody>, BoxFuture<'static, Result<http::Response<BoxBody>>>>,
}

impl HttpService {
    pub fn new<S>(service: S) -> Self
    where
        S: tower::Service<http::Request<BoxBody>, Response = http::Response<BoxBody>>
            + Send
            + 'static,
        S::Future: Send + 'static,
        S::Error: Into<BoxError>,
    {
        let inner = Buffer::new(
            BoxService::new(service.map_err(|e| Error::Service(e.into()))),
            1024,
        );

        Self { inner }
    }
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Failed to parse URI")]
    UriParse,
    #[error("Invalid URI")]
    Uri(#[source] http::uri::InvalidUri),
    #[error("Invalid URI")]
    UriParts(#[source] http::uri::InvalidUriParts),
    #[error("HTTP Error")]
    Http(
        #[from]
        #[source]
        http::Error,
    ),
    #[error("Failed to convert data into response as it's not in UTF-8")]
    InvalidUtf8(#[source] std::string::FromUtf8Error),
    #[error("Invalid JSON")]
    Json(#[source] serde_path_to_error::Error<serde_json::Error>),
    #[error("Error while queuing client for request")]
    Service(#[source] BoxError),
    #[error("Building query failed")]
    BuildQuery(
        #[source]
        #[from]
        serde_urlencoded::ser::Error,
    ),
    #[error(transparent)]
    Other(#[from] BoxError),
}
