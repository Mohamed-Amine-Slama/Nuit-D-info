use mnemosyne::musee::Musee;
use mnemosyne::votes::VoteStore;
use mnemosyne::{AppState, app};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn env(cle: &str, defaut: &str) -> String {
    std::env::var(cle).unwrap_or_else(|_| defaut.to_string())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let musee = Musee::charger(Path::new(&env("DATA_PATH", "data/musee.json")))?;
    let votes = VoteStore::ouvrir(PathBuf::from(env("VOTES_PATH", "data/votes.json")), &musee);
    let state = AppState { musee: Arc::new(musee), votes: Arc::new(votes), web_dir: PathBuf::from(env("WEB_DIR", "web")) };
    let port = env("PORT", "3000");
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    println!("Mnémosyne 2046 : http://localhost:{port}");
    axum::serve(listener, app(state).into_make_service_with_connect_info::<SocketAddr>()).await?;
    Ok(())
}
