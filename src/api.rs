use crate::terminal::est_terminal;
use crate::votes::{ErreurVote, Source, lettre_choix};
use crate::{AppState, ip_client};
use axum::extract::rejection::JsonRejection;
use crate::musee::Musee;
use axum::extract::{ConnectInfo, Path, Query, State};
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

/// `?lang=en` gives the English texts; anything else, French. The JSON shapes stay the same.
#[derive(Deserialize)]
struct Langue {
    lang: Option<String>,
}

impl Langue {
    fn musee<'a>(&self, s: &'a AppState) -> &'a Musee {
        if self.lang.as_deref() == Some("en") { &s.musee_en } else { &s.musee }
    }
}

pub fn statut_erreur(e: &ErreurVote) -> StatusCode {
    match e {
        ErreurVote::EtapeInconnue => StatusCode::NOT_FOUND,
        ErreurVote::ChoixInvalide => StatusCode::BAD_REQUEST,
        ErreurVote::TropRapide => StatusCode::TOO_MANY_REQUESTS,
    }
}

async fn passe(State(s): State<AppState>, Query(l): Query<Langue>) -> Response {
    Json(&l.musee(&s).passe).into_response()
}

async fn futur(State(s): State<AppState>, Query(l): Query<Langue>) -> Response {
    Json(s.votes.vue_futur(l.musee(&s))).into_response()
}

async fn etape(State(s): State<AppState>, Path(annee): Path<String>, Query(l): Query<Langue>) -> Response {
    match annee.parse().ok().and_then(|a| s.votes.vue_etape(l.musee(&s), a)) {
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
    Query(l): Query<Langue>,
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
        Ok(()) => Json(s.votes.vue_apres_vote(l.musee(&s), annee, lettre)).into_response(),
        Err(e) => erreur(statut_erreur(&e), &format!("{e:?}")),
    }
}

async fn expo(State(s): State<AppState>, Path(id): Path<String>, Query(l): Query<Langue>) -> Response {
    let musee = l.musee(&s);
    if let Some(p) = musee.passe_par_id(&id) {
        return Json(p).into_response();
    }
    match s.votes.vue_option(musee, &id) {
        Some(o) => Json(o).into_response(),
        None => erreur(StatusCode::NOT_FOUND, "souvenir inconnu"),
    }
}
