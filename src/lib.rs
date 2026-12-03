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

/// Behind Railway's proxy the socket address is the proxy's. Railway's edge sets X-Real-IP to the client's
/// address (X-Forwarded-For is passed through as the client sent it, so it can be forged).
/// shortcut: trusts X-Real-IP from Railway only, if a CDN goes in front, read the CDN's client-IP header instead.
pub fn ip_client(headers: &HeaderMap, peer: Option<SocketAddr>) -> IpAddr {
    headers
        .get("x-real-ip")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse().ok())
        .or(peer.map(|p| p.ip()))
        .unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ip_client_ignore_l_ip_forgee() {
        let mut h = HeaderMap::new();
        h.insert("x-forwarded-for", "6.6.6.6".parse().unwrap());
        h.insert("x-real-ip", "203.0.113.7".parse().unwrap());
        assert_eq!(ip_client(&h, None), "203.0.113.7".parse::<IpAddr>().unwrap());
    }
}
