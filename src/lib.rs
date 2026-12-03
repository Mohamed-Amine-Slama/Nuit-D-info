pub mod api;
pub mod efface;
pub mod musee;
pub mod pages;
pub mod terminal;
pub mod votes;

use axum::Router;
use axum::http::HeaderMap;
use musee::Musee;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use votes::VoteStore;

#[derive(Clone)]
pub struct AppState {
    pub musee: Arc<Musee>,
    pub votes: Arc<VoteStore>,
    pub web_dir: PathBuf,
}

pub fn app(state: AppState) -> Router {
    Router::new().merge(api::routes()).merge(pages::routes()).fallback(pages::repli).with_state(state)
}

/// Behind Railway's proxy the socket address is the proxy's, so the first X-Forwarded-For wins.
pub fn ip_client(headers: &HeaderMap, peer: Option<SocketAddr>) -> IpAddr {
    headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .and_then(|v| v.trim().parse().ok())
        .or(peer.map(|p| p.ip()))
        .unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST))
}
