use crate::api::statut_erreur;
use crate::terminal::{ecrans, veut_texte};
use crate::votes::{ErreurVote, Source, lettre_choix};
use crate::{AppState, ip_client};
use axum::body::{Body, Bytes};
use axum::extract::rejection::FormRejection;
use axum::extract::{ConnectInfo, Form, Path, Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, VARY};
use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use axum::{Extension, Router};
use futures_util::StreamExt;
use serde::Deserialize;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::time::Duration;
use tower::ServiceExt;
use tower_http::services::ServeDir;

const ENTETES_TEXTE: [(axum::http::HeaderName, &str); 3] =
    [(CONTENT_TYPE, "text/plain; charset=utf-8"), (VARY, "User-Agent, Accept"), (CACHE_CONTROL, "no-store")];

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(accueil))
        .route("/passe", get(passe))
        .route("/futur", get(futur))
        .route("/futur/bilan", get(bilan))
        .route("/futur/{annee}", get(etape).post(voter))
        .route("/musee", get(musee))
        .route("/miroir", get(miroir))
        .route("/expo/{id}", get(expo))
        .route("/voyage", get(voyage))
        .route("/film.mp4", get(|| async { Redirect::temporary(FILM) }))
}

/// The site's film recorded by tools/film.mjs, kept on R2 with the photos so the server doesn't stream it.
const FILM: &str = "https://pub-0b8ba08cf2734622bf6403b322e68d97.r2.dev/film.mp4";

/// Some(base URL) when the client wants the terminal version, None for a browser.
fn base_texte(headers: &HeaderMap, uri: &Uri) -> Option<String> {
    if !veut_texte(headers, uri.query()) {
        return None;
    }
    let lire = |k: &str| headers.get(k).and_then(|v| v.to_str().ok()).map(str::to_string);
    let hote = lire("x-forwarded-host").or_else(|| lire("host")).unwrap_or_else(|| "localhost:3000".into());
    let local = hote.starts_with("localhost") || hote.starts_with("127.");
    let proto = lire("x-forwarded-proto").unwrap_or_else(|| if local { "http" } else { "https" }.into());
    Some(format!("{proto}://{hote}"))
}

fn texte(status: StatusCode, lignes: Vec<String>) -> Response {
    let mut corps = lignes.join("\n");
    corps.push('\n');
    (status, ENTETES_TEXTE, corps).into_response()
}

/// Streams each chunk after its delay in ms.
fn flux(morceaux: Vec<(u64, String)>) -> Response {
    let flux = futures_util::stream::iter(morceaux).then(|(ms, s)| async move {
        tokio::time::sleep(Duration::from_millis(ms)).await;
        Ok::<_, Infallible>(Bytes::from(s))
    });
    (StatusCode::OK, ENTETES_TEXTE, Body::from_stream(flux)).into_response()
}

/// Lines appear one by one (append-only, so a recorded copy reads the same), 1.5 s at most in total.
fn texte_anime(lignes: Vec<String>) -> Response {
    let delai = (1500 / lignes.len().max(1) as u64).min(40);
    flux(lignes.into_iter().enumerate().map(|(i, l)| (if i == 0 { 0 } else { delai }, l + "\n")).collect())
}

async fn voyage(State(s): State<AppState>, headers: HeaderMap, uri: Uri) -> Response {
    page(&s, &headers, &uri, |b| flux(ecrans::voyage(b))).await
}

async fn html(s: &AppState) -> Response {
    match tokio::fs::read(s.web_dir.join("index.html")).await {
        Ok(octets) => ([(CONTENT_TYPE, "text/html; charset=utf-8"), (VARY, "User-Agent, Accept")], octets).into_response(),
        Err(_) => (StatusCode::NOT_FOUND, "index.html manquant").into_response(),
    }
}

const ETAPES_CONNUES: &str = "Les étapes de l'avenir sont 2031, 2036, 2041 et 2046.";

fn introuvable(base: &str, detail: &str) -> Response {
    texte(StatusCode::NOT_FOUND, ecrans::erreur("Ce souvenir n'existe pas (encore).", detail, base))
}

/// One path, two clients: the browser gets the team's app, curl gets the screen built for the base URL.
async fn page(s: &AppState, headers: &HeaderMap, uri: &Uri, ecran: impl FnOnce(&str) -> Response) -> Response {
    match base_texte(headers, uri) {
        Some(b) => ecran(&b),
        None => html(s).await,
    }
}

async fn accueil(State(s): State<AppState>, headers: HeaderMap, uri: Uri) -> Response {
    page(&s, &headers, &uri, |b| texte_anime(ecrans::accueil(s.votes.vue_futur(&s.musee).memoire_collective, b))).await
}

async fn passe(State(s): State<AppState>, headers: HeaderMap, uri: Uri) -> Response {
    page(&s, &headers, &uri, |b| texte_anime(ecrans::passe(&s.musee, b))).await
}

async fn futur(State(s): State<AppState>, headers: HeaderMap, uri: Uri) -> Response {
    page(&s, &headers, &uri, |b| texte(StatusCode::OK, ecrans::futur(&s.votes.vue_futur(&s.musee), b))).await
}

async fn bilan(State(s): State<AppState>, headers: HeaderMap, uri: Uri) -> Response {
    page(&s, &headers, &uri, |b| texte(StatusCode::OK, ecrans::bilan(&s.votes.vue_futur(&s.musee), b))).await
}

async fn musee(State(s): State<AppState>, headers: HeaderMap, uri: Uri) -> Response {
    page(&s, &headers, &uri, |_| texte(StatusCode::OK, ecrans::musee(&s.musee, &s.votes.vue_futur(&s.musee)))).await
}

async fn miroir(State(s): State<AppState>, headers: HeaderMap, uri: Uri) -> Response {
    page(&s, &headers, &uri, |b| texte(StatusCode::OK, ecrans::miroir(b))).await
}

async fn etape(State(s): State<AppState>, Path(annee): Path<String>, headers: HeaderMap, uri: Uri) -> Response {
    page(&s, &headers, &uri, |b| match annee.parse().ok().and_then(|a| s.votes.vue_etape(&s.musee, a)) {
        Some(e) => texte(StatusCode::OK, ecrans::etape(&e, b)),
        None => introuvable(b, ETAPES_CONNUES),
    })
    .await
}

async fn expo(State(s): State<AppState>, Path(id): Path<String>, headers: HeaderMap, uri: Uri) -> Response {
    page(&s, &headers, &uri, |b| {
        if let Some(p) = s.musee.passe_par_id(&id) {
            return texte(StatusCode::OK, ecrans::expo_passe(p));
        }
        match s.votes.vue_option(&s.musee, &id) {
            Some(o) => texte(StatusCode::OK, ecrans::expo_futur(&o, b)),
            None => introuvable(b, "Ce souvenir n'est pas dans le musée. Le couloir complet : /musee"),
        }
    })
    .await
}

#[derive(Deserialize)]
struct FormChoix {
    choix: Option<String>,
}

async fn voter(
    State(s): State<AppState>,
    Path(annee): Path<String>,
    headers: HeaderMap,
    uri: Uri,
    connect: Option<Extension<ConnectInfo<SocketAddr>>>,
    form: Result<Form<FormChoix>, FormRejection>,
) -> Response {
    let Some(b) = base_texte(&headers, &uri) else { return Redirect::to(&format!("/futur/{annee}")).into_response() };
    let Some((a, avant)) = annee.parse().ok().and_then(|a| s.votes.vue_etape(&s.musee, a).map(|v| (a, v))) else {
        return introuvable(&b, ETAPES_CONNUES);
    };
    let usage = format!("Choisissez a, b ou c. Exemple : curl -sL -d \"choix=a\" {b}/futur/{a}");
    let Some(lettre) = form.ok().and_then(|Form(f)| f.choix).and_then(|c| lettre_choix(&c)) else {
        return texte(StatusCode::BAD_REQUEST, ecrans::erreur("Choix manquant ou invalide.", &usage, &b));
    };
    let ip = ip_client(&headers, connect.map(|Extension(ConnectInfo(adr))| adr));
    match s.votes.voter(&s.musee, a, lettre, ip, Source::Terminal) {
        Ok(()) => match s.votes.vue_apres_vote(&s.musee, a, lettre) {
            Some(apres) => texte(StatusCode::OK, ecrans::vote_ok(&avant, &apres, lettre, &b)),
            None => introuvable(&b, "Étape disparue."),
        },
        Err(e) => {
            let (titre, detail) = match e {
                ErreurVote::ChoixInvalide => ("Choix invalide.", usage.clone()),
                ErreurVote::TropRapide => ("Doucement !", "Un vote toutes les 3 secondes par étape. Réessayez dans un instant.".to_string()),
                ErreurVote::EtapeInconnue => ("Cette étape n'existe pas.", usage.clone()),
            };
            texte(statut_erreur(&e), ecrans::erreur(titre, &detail, &b))
        }
    }
}

/// Files from web/ first (the team's JS/CSS, whatever the Accept header), then text 404 for curl or the SPA's index.html.
pub async fn repli(State(s): State<AppState>, req: Request) -> Response {
    let (headers, uri) = (req.headers().clone(), req.uri().clone());
    let Ok(res) = ServeDir::new(&s.web_dir).append_index_html_on_directories(false).oneshot(req).await;
    if res.status() != StatusCode::NOT_FOUND {
        // no-cache = revalidate (cheap 304): a new deploy reaches returning visitors at once, no stale app.js.
        let mut res = res.map(Body::new);
        res.headers_mut().entry(CACHE_CONTROL).or_insert(HeaderValue::from_static("no-cache"));
        return res;
    }
    match base_texte(&headers, &uri) {
        Some(b) => introuvable(&b, &format!("Rien à l'adresse {}. Essayez une des commandes ci-dessous.", uri.path())),
        None => html(&s).await,
    }
}
