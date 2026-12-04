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
use tower_http::CompressionLevel;
use tower_http::compression::CompressionLayer;
use tower_http::compression::predicate::{DefaultPredicate, NotForContentType, Predicate};
use votes::VoteStore;

#[derive(Clone)]
pub struct AppState {
    pub musee: Arc<Musee>,
    pub musee_en: Arc<Musee>,
    pub votes: Arc<VoteStore>,
    pub web_dir: PathBuf,
}

impl AppState {
    pub fn new(musee: Musee, votes: VoteStore, web_dir: PathBuf) -> AppState {
        AppState { musee_en: Arc::new(musee.en()), musee: Arc::new(musee), votes: Arc::new(votes), web_dir }
    }
}

pub fn app(state: AppState) -> Router {
    // Brotli or gzip, as the client asks. Level 5: Brotli 5 beats gzip on our JSON and on a 130 KB JS bundle at gzip's
    // speed, while tower-http's default Brotli 4 loses to gzip. curl screens stay plain: curl only asks with
    // --compressed, and a compressor would hold back the animated lines instead of sending each one as it comes.
    let compression = CompressionLayer::new()
        .quality(CompressionLevel::Precise(5))
        .compress_when(DefaultPredicate::new().and(NotForContentType::const_new("text/plain")));
    Router::new().merge(api::routes()).merge(pages::routes()).fallback(pages::repli).layer(compression).with_state(state)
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
