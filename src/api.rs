use crate::terminal::est_terminal;
use crate::votes::{ErreurVote, Source, lettre_choix};
use crate::{AppState, ip_client};
use axum::extract::rejection::JsonRejection;
use axum::extract::{ConnectInfo, Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Extension, Json, Router};
use serde::Deserialize;
use std::net::SocketAddr;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/passe", get(passe))
        .route("/api/futur", get(futur))
        .route("/api/futur/{annee}", get(etape).post(voter))
        .route("/api/expo/{id}", get(expo))
}

fn erreur(status: StatusCode, message: &str) -> Response {
    (status, Json(serde_json::json!({ "erreur": message }))).into_response()
}

pub fn statut_erreur(e: &ErreurVote) -> StatusCode {
    match e {
        ErreurVote::EtapeInconnue => StatusCode::NOT_FOUND,
        ErreurVote::ChoixInvalide => StatusCode::BAD_REQUEST,
        ErreurVote::TropRapide => StatusCode::TOO_MANY_REQUESTS,
    }
}

async fn passe(State(s): State<AppState>) -> Response {
    Json(&s.musee.passe).into_response()
}

async fn futur(State(s): State<AppState>) -> Response {
    Json(s.votes.vue_futur(&s.musee)).into_response()
}

async fn etape(State(s): State<AppState>, Path(annee): Path<String>) -> Response {
    match annee.parse().ok().and_then(|a| s.votes.vue_etape(&s.musee, a)) {
        Some(v) => Json(v).into_response(),
        None => erreur(StatusCode::NOT_FOUND, "étape inconnue"),
    }
}

#[derive(Deserialize)]
struct Choix {
    choix: String,
}

async fn voter(
    State(s): State<AppState>,
    Path(annee): Path<String>,
    headers: HeaderMap,
    connect: Option<Extension<ConnectInfo<SocketAddr>>>,
    corps: Result<Json<Choix>, JsonRejection>,
) -> Response {
    let Ok(annee) = annee.parse::<u16>() else { return erreur(StatusCode::NOT_FOUND, "étape inconnue") };
    let Ok(Json(choix)) = corps else { return erreur(StatusCode::BAD_REQUEST, "corps attendu : {\"choix\":\"a\"}") };
    let Some(lettre) = lettre_choix(&choix.choix) else { return erreur(StatusCode::BAD_REQUEST, "choix attendu : a, b ou c") };
    let ip = ip_client(&headers, connect.map(|Extension(ConnectInfo(a))| a));
    let source = if est_terminal(&headers) { Source::Terminal } else { Source::Site };
    match s.votes.voter(&s.musee, annee, lettre, ip, source) {
        Ok(()) => Json(s.votes.vue_apres_vote(&s.musee, annee, lettre)).into_response(),
        Err(e) => erreur(statut_erreur(&e), &format!("{e:?}")),
    }
}

async fn expo(State(s): State<AppState>, Path(id): Path<String>) -> Response {
    if let Some(p) = s.musee.passe_par_id(&id) {
        return Json(p).into_response();
    }
    match s.votes.vue_option(&s.musee, &id) {
        Some(o) => Json(o).into_response(),
        None => erreur(StatusCode::NOT_FOUND, "souvenir inconnu"),
    }
}
