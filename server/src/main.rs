// Mnémosyne 2046 · serveur.
//   /api/...         API JSON (contrat du brief, inchangé)
//   pages            rendu HTML côté serveur (SSR) dans web/index.html, puis l'app monopage prend le relais
//                    version texte 80 colonnes pour curl / wget / Accept: text/plain
//   /css /js /mock /img   fichiers statiques de web/
//
// Variables d'environnement :
//   PORT (8080) · WEB_DIR (web) · DATA_FILE (data/musee.json)
//   SEED_FILE (data/votes-depart.json) · VOTES_FILE (data/votes.json) · TRUST_PROXY (1 derrière un proxy)
mod model;
mod pages;
mod text;

use axum::{
    body::Bytes,
    extract::{ConnectInfo, Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{any, get},
    Json, Router,
};
use model::{Futur, Lang, Musee};
use serde_json::json;
use std::{
    collections::{HashMap, VecDeque},
    net::{IpAddr, SocketAddr},
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tower_http::services::ServeDir;

pub struct App {
    pub musee: Musee,
    votes: Mutex<HashMap<String, u64>>,
    limiter: Mutex<HashMap<IpAddr, VecDeque<Instant>>>,
    votes_file: PathBuf,
    save_lock: tokio::sync::Mutex<()>,
    pub web_dir: PathBuf,
    trust_proxy: bool,
}
type Shared = Arc<App>;

// Anti-rafale : au plus RATE_MAX votes par adresse sur RATE_WINDOW.
// Généreux, car toute une salle peut partager la même adresse (wifi de la Nuit de l'Info).
const RATE_MAX: usize = 10;
const RATE_WINDOW: Duration = Duration::from_secs(10);

impl App {
    pub fn votes(&self) -> HashMap<String, u64> {
        self.votes.lock().unwrap().clone()
    }
    pub fn futur(&self, lang: Lang) -> Futur {
        self.musee.futur(&self.votes.lock().unwrap(), lang)
    }
    pub fn passe(&self, lang: Lang) -> Vec<model::Past> {
        self.musee.passe(lang)
    }

    fn allow(&self, ip: IpAddr) -> bool {
        let now = Instant::now();
        let mut map = self.limiter.lock().unwrap();
        if map.len() > 50_000 {
            map.retain(|_, q| q.back().is_some_and(|t| now.duration_since(*t) < RATE_WINDOW));
        }
        let q = map.entry(ip).or_default();
        while q.front().is_some_and(|t| now.duration_since(*t) >= RATE_WINDOW) {
            q.pop_front();
        }
        if q.len() >= RATE_MAX {
            return false;
        }
        q.push_back(now);
        true
    }

    /// Enregistre un vote. Erreurs : 404 année inconnue · 400 mauvais choix · 429 trop vite.
    fn vote(self: &Arc<Self>, annee: i32, choix: &str, ip: IpAddr, l: Lang) -> Result<model::Step, (StatusCode, &'static str)> {
        let def = self.musee.step_def(annee).ok_or((StatusCode::NOT_FOUND, l.t("Année inconnue", "Unknown year")))?;
        let opt = def.options.iter().find(|o| o.lettre == choix)
            .ok_or((StatusCode::BAD_REQUEST, l.t("Choix invalide : a, b ou c", "Invalid choice: a, b or c")))?;
        if !self.allow(ip) {
            return Err((StatusCode::TOO_MANY_REQUESTS, l.t("Trop de votes d’affilée, réessayez dans quelques secondes", "Too many votes in a row, try again in a few seconds")));
        }
        let (step, snapshot) = {
            let mut v = self.votes.lock().unwrap();
            *v.entry(opt.id.clone()).or_insert(0) += 1;
            (self.musee.step(def, &v, l), v.clone())
        };
        let me = self.clone();
        tokio::spawn(async move { me.save(snapshot).await });
        Ok(step)
    }

    async fn save(&self, snapshot: HashMap<String, u64>) {
        let _g = self.save_lock.lock().await;
        let tmp = self.votes_file.with_extension("json.tmp");
        let body = match serde_json::to_vec_pretty(&snapshot) { Ok(b) => b, Err(_) => return };
        if let Err(e) = tokio::fs::write(&tmp, body).await {
            eprintln!("sauvegarde des votes impossible : {e}");
            return;
        }
        if let Err(e) = tokio::fs::rename(&tmp, &self.votes_file).await {
            eprintln!("sauvegarde des votes impossible : {e}");
        }
    }

    fn client_ip(&self, addr: SocketAddr, headers: &HeaderMap) -> IpAddr {
        if self.trust_proxy {
            if let Some(ip) = headers
                .get("x-forwarded-for")
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.split(',').next())
                .and_then(|s| s.trim().parse().ok())
            {
                return ip;
            }
        }
        addr.ip()
    }
}

/// Langue : ?lang=… puis cookie « lang » (posé par le bouton FR/EN) puis Accept-Language ; français par défaut.
pub fn lang_of(h: &HeaderMap, q: &HashMap<String, String>) -> Lang {
    let parse = |v: &str| match v.trim().get(..2).map(|x| x.to_ascii_lowercase()).as_deref() {
        Some("en") => Some(Lang::En),
        Some("fr") => Some(Lang::Fr),
        _ => None,
    };
    if let Some(l) = q.get("lang").and_then(|v| parse(v)) {
        return l;
    }
    let cookie = h.get_all(header::COOKIE).iter().filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(';'))
        .find_map(|kv| kv.trim().strip_prefix("lang=").and_then(parse));
    if let Some(l) = cookie {
        return l;
    }
    h.get(header::ACCEPT_LANGUAGE).and_then(|v| v.to_str().ok()).and_then(|v| v.split(',').next()).and_then(parse).unwrap_or(Lang::Fr)
}
type Q = Query<HashMap<String, String>>;

fn env_path(key: &str, default: &str) -> PathBuf {
    std::env::var(key).map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(default))
}

fn load_votes(votes_file: &PathBuf, seed_file: &PathBuf, musee: &Musee) -> HashMap<String, u64> {
    let read = |p: &PathBuf| -> Option<HashMap<String, u64>> { serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok() };
    let mut votes = read(votes_file).or_else(|| read(seed_file)).unwrap_or_default();
    // Seules les options connues comptent ; les autres sont initialisées à 0.
    let known: Vec<String> = musee.futur.iter().flat_map(|s| s.options.iter().map(|o| o.id.clone())).collect();
    votes.retain(|k, _| known.contains(k));
    for id in known {
        votes.entry(id).or_insert(0);
    }
    votes
}

#[tokio::main]
async fn main() {
    let data_file = env_path("DATA_FILE", "data/musee.json");
    let seed_file = env_path("SEED_FILE", "data/votes-depart.json");
    let votes_file = env_path("VOTES_FILE", "data/votes.json");
    let web_dir = env_path("WEB_DIR", "web");
    let musee = Musee::load(&data_file).unwrap_or_else(|e| {
        eprintln!("Impossible de charger le contenu : {e}");
        std::process::exit(1);
    });
    let votes = load_votes(&votes_file, &seed_file, &musee);
    if let Some(dir) = votes_file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let app = Arc::new(App {
        musee,
        votes: Mutex::new(votes),
        limiter: Mutex::new(HashMap::new()),
        votes_file,
        save_lock: tokio::sync::Mutex::new(()),
        web_dir: web_dir.clone(),
        trust_proxy: std::env::var("TRUST_PROXY").is_ok_and(|v| v == "1" || v == "true"),
    });

    let router = Router::new()
        // API JSON
        .route("/api/passe", get(api_passe))
        .route("/api/futur", get(api_futur))
        .route("/api/futur/:annee", get(api_etape).post(api_voter))
        .route("/api/expo/:id", get(api_expo))
        .route("/api/*rest", any(|h: HeaderMap, q: Q| async move { api_err(StatusCode::NOT_FOUND, lang_of(&h, &q).t("Route d’API inconnue", "Unknown API route")) }))
        // Pages (SSR ou texte)
        .route("/", get(|s: State<Shared>, h: HeaderMap, q: Q| async move { page(&s, &h, &q, pages::Page::Entree) }))
        .route("/passe", get(|s: State<Shared>, h: HeaderMap, q: Q| async move { page(&s, &h, &q, pages::Page::Passe) }))
        .route("/futur", get(|s: State<Shared>, h: HeaderMap, q: Q| async move { page(&s, &h, &q, pages::Page::Futur) }))
        .route("/futur/bilan", get(|s: State<Shared>, h: HeaderMap, q: Q| async move { page(&s, &h, &q, pages::Page::Bilan) }))
        .route("/futur/:annee", get(p_etape).post(form_vote))
        .route("/musee", get(|s: State<Shared>, h: HeaderMap, q: Q| async move { page(&s, &h, &q, pages::Page::Musee) }))
        .route("/expo/:id", get(|s: State<Shared>, h: HeaderMap, q: Q, Path(id): Path<String>| async move { page(&s, &h, &q, pages::Page::Expo(id)) }))
        // Fichiers statiques
        .nest_service("/css", ServeDir::new(web_dir.join("css")))
        .nest_service("/js", ServeDir::new(web_dir.join("js")))
        .nest_service("/mock", ServeDir::new(web_dir.join("mock")))
        .nest_service("/img", ServeDir::new(web_dir.join("img")))
        .fallback(|s: State<Shared>, h: HeaderMap, q: Q| async move { page(&s, &h, &q, pages::Page::NotFound) })
        .with_state(app);

    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8080);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await.unwrap_or_else(|e| {
        eprintln!("Port {port} indisponible : {e}");
        std::process::exit(1);
    });
    println!("Mnémosyne 2046 · http://localhost:{port}  (essayez aussi : curl localhost:{port})");
    axum::serve(listener, router.into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .unwrap();
}

// ------------------------------------------------------------------ API JSON
fn api_err(status: StatusCode, msg: &str) -> Response {
    let mut r = (status, Json(json!({ "erreur": msg }))).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    if status == StatusCode::TOO_MANY_REQUESTS {
        r.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("5"));
    }
    r
}
fn api_ok<T: serde::Serialize>(v: T) -> Response {
    let mut r = Json(v).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

async fn api_passe(State(s): State<Shared>, h: HeaderMap, Query(q): Q) -> Response {
    api_ok(s.passe(lang_of(&h, &q)))
}
async fn api_futur(State(s): State<Shared>, h: HeaderMap, Query(q): Q) -> Response {
    api_ok(s.futur(lang_of(&h, &q)))
}
async fn api_etape(State(s): State<Shared>, h: HeaderMap, Query(q): Q, Path(annee): Path<String>) -> Response {
    let l = lang_of(&h, &q);
    let Some(def) = annee.parse().ok().and_then(|a| s.musee.step_def(a)) else {
        return api_err(StatusCode::NOT_FOUND, l.t("Année inconnue", "Unknown year"));
    };
    api_ok(s.musee.step(def, &s.votes(), l))
}
async fn api_expo(State(s): State<Shared>, h: HeaderMap, Query(q): Q, Path(id): Path<String>) -> Response {
    let l = lang_of(&h, &q);
    match s.musee.expo(&id, &s.votes(), l) {
        Some(e) => api_ok(e),
        None => api_err(StatusCode::NOT_FOUND, l.t("Exposition introuvable", "Exhibit not found")),
    }
}

#[derive(serde::Deserialize)]
struct VoteBody {
    choix: String,
}

async fn api_voter(
    State(s): State<Shared>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Q,
    Path(annee): Path<String>,
    body: Bytes,
) -> Response {
    let l = lang_of(&headers, &q);
    let Ok(annee) = annee.parse::<i32>() else { return api_err(StatusCode::NOT_FOUND, l.t("Année inconnue", "Unknown year")) };
    if s.musee.step_def(annee).is_none() {
        return api_err(StatusCode::NOT_FOUND, l.t("Année inconnue", "Unknown year"));
    }
    let Ok(VoteBody { choix }) = serde_json::from_slice::<VoteBody>(&body) else {
        return api_err(StatusCode::BAD_REQUEST, l.t("Corps attendu : {\"choix\":\"a\"}", "Expected body: {\"choix\":\"a\"}"));
    };
    match s.vote(annee, &choix, s.client_ip(addr, &headers), l) {
        Ok(step) => api_ok(step),
        Err((st, msg)) => api_err(st, msg),
    }
}

// ------------------------------------------------------------------ Pages
/// Navigateur → HTML rendu côté serveur ; curl, wget, Accept: text/plain → texte 80 colonnes.
pub fn wants_text(h: &HeaderMap) -> bool {
    let ua = h.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("").to_ascii_lowercase();
    if ["curl/", "wget/", "httpie/", "libfetch", "powershell"].iter().any(|k| ua.contains(k)) {
        return true;
    }
    let accept = h.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or("");
    accept.contains("text/plain") && !accept.contains("text/html")
}

fn page(s: &Shared, h: &HeaderMap, q: &HashMap<String, String>, p: pages::Page) -> Response {
    let text = wants_text(h);
    let l = lang_of(h, q);
    let (status, body, ctype) = if text {
        let (st, t) = text::render(s, h, &p, l);
        (st, t, "text/plain; charset=utf-8")
    } else {
        let (st, t) = pages::render(s, &p, l);
        (st, t, "text/html; charset=utf-8")
    };
    let mut r = (status, body).into_response();
    let hd = r.headers_mut();
    hd.insert(header::CONTENT_TYPE, HeaderValue::from_static(ctype));
    hd.insert(header::VARY, HeaderValue::from_static("User-Agent, Accept, Accept-Language, Cookie"));
    hd.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    r
}

async fn p_etape(State(s): State<Shared>, h: HeaderMap, Path(annee): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let p = match annee.parse::<i32>() {
        Ok(a) if s.musee.step_def(a).is_some() => pages::Page::Etape(a, q.get("vote").filter(|v| ["a", "b", "c"].contains(&v.as_str())).cloned()),
        _ => pages::Page::NotFound,
    };
    page(&s, &h, &q, p)
}

/// Vote sans JavaScript : formulaire classique (choix=a), puis redirection vers les résultats.
/// Marche aussi avec curl : curl -L -d choix=a http://…/futur/2030
async fn form_vote(
    State(s): State<Shared>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Q,
    Path(annee): Path<String>,
    body: Bytes,
) -> Response {
    let l = lang_of(&headers, &q);
    let choix = String::from_utf8_lossy(&body)
        .split('&')
        .find_map(|kv| kv.strip_prefix("choix=").map(|v| v.trim().to_string()))
        .unwrap_or_default();
    let Ok(annee) = annee.parse::<i32>() else { return page(&s, &headers, &q, pages::Page::NotFound) };
    match s.vote(annee, &choix, s.client_ip(addr, &headers), l) {
        Ok(_) => {
            let lq = if q.contains_key("lang") { format!("&lang={}", l.code()) } else { String::new() };
            Redirect::to(&format!("/futur/{annee}?vote={choix}{lq}")).into_response()
        }
        Err((StatusCode::NOT_FOUND, _)) => page(&s, &headers, &q, pages::Page::NotFound),
        Err((st, msg)) => {
            let mut r = page(&s, &headers, &q, pages::Page::Erreur(annee, msg.to_string()));
            *r.status_mut() = st;
            r
        }
    }
}
