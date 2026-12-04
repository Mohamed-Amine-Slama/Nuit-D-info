use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use mnemosyne::musee::Musee;
use mnemosyne::votes::VoteStore;
use mnemosyne::{AppState, app};
use serde_json::Value;
use std::path::{Path, PathBuf};
use tower::ServiceExt;

fn dossier_tmp(nom: &str) -> PathBuf {
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let d = std::env::temp_dir().join(format!("mnemo-routes-{nom}-{n}"));
    std::fs::create_dir_all(d.join("web")).unwrap();
    std::fs::write(d.join("web/index.html"), "<!DOCTYPE html><html lang=\"fr\"><body>site</body></html>").unwrap();
    std::fs::write(d.join("web/test-asset.js"), "console.log('asset');").unwrap();
    d
}

fn test_app(nom: &str) -> Router {
    let d = dossier_tmp(nom);
    let musee = Musee::charger(Path::new("data/musee.json")).unwrap();
    let votes = VoteStore::ouvrir(d.join("votes.json"));
    app(AppState::new(musee, votes, d.join("web")))
}

async fn envoyer(app: &Router, req: Request<Body>) -> (StatusCode, HeaderMap, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let (parts, body) = res.into_parts();
    let octets = body.collect().await.unwrap().to_bytes();
    (parts.status, parts.headers, String::from_utf8_lossy(&octets).into_owned())
}

fn get(uri: &str) -> Request<Body> {
    Request::get(uri).body(Body::empty()).unwrap()
}

fn post_json(uri: &str, json: &str, ip: &str) -> Request<Body> {
    Request::post(uri)
        .header("content-type", "application/json")
        .header("x-real-ip", ip)
        .body(Body::from(json.to_string()))
        .unwrap()
}

async fn votes_option(app: &Router, annee: u16, lettre: &str) -> u64 {
    let (_, _, corps) = envoyer(app, get(&format!("/api/futur/{annee}"))).await;
    let v: Value = serde_json::from_str(&corps).unwrap();
    v["options"].as_array().unwrap().iter().find(|o| o["lettre"] == lettre).unwrap()["votes"].as_u64().unwrap()
}

#[tokio::test]
async fn api_futur_forme() {
    let app = test_app("forme");
    let (st, _, corps) = envoyer(&app, get("/api/futur")).await;
    assert_eq!(st, StatusCode::OK);
    let v: Value = serde_json::from_str(&corps).unwrap();
    assert!(v["memoire_collective"].is_f64());
    let etapes = v["etapes"].as_array().unwrap();
    assert_eq!(etapes.len(), 4);
    for e in etapes {
        let opts = e["options"].as_array().unwrap();
        assert_eq!(opts.len(), 3);
        for o in opts {
            for champ in ["id", "annee", "lettre", "aile", "titre", "texte_efface", "votes", "part", "clarte", "chemin"] {
                assert!(o.get(champ).is_some(), "champ manquant {champ}");
            }
        }
    }
}

#[tokio::test]
async fn api_vote_json() {
    let app = test_app("vote-json");
    let avant = votes_option(&app, 2031, "a").await;
    let (st, _, _) = envoyer(&app, post_json("/api/futur/2031", r#"{"choix":"a"}"#, "5.5.5.5")).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(votes_option(&app, 2031, "a").await, avant + 1);
}

#[tokio::test]
async fn api_vote_400() {
    let app = test_app("vote-400");
    let (st, _, _) = envoyer(&app, post_json("/api/futur/2031", r#"{"choix":"z"}"#, "5.5.5.6")).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, _, _) = envoyer(&app, post_json("/api/futur/2031", "pas du json", "5.5.5.6")).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn api_vote_404() {
    let app = test_app("vote-404");
    let (st, _, _) = envoyer(&app, post_json("/api/futur/2030", r#"{"choix":"a"}"#, "5.5.5.7")).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn api_vote_429() {
    let app = test_app("vote-429");
    envoyer(&app, post_json("/api/futur/2036", r#"{"choix":"b"}"#, "5.5.5.8")).await;
    let (st, _, _) = envoyer(&app, post_json("/api/futur/2036", r#"{"choix":"c"}"#, "5.5.5.8")).await;
    assert_eq!(st, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn api_expo() {
    let app = test_app("expo");
    let (st, _, corps) = envoyer(&app, get("/api/expo/graphene-eau-2036")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(corps.contains("texte_efface"));
    let (st, _, _) = envoyer(&app, get("/api/expo/smartphone-2007")).await;
    assert_eq!(st, StatusCode::OK);
    let (st, _, _) = envoyer(&app, get("/api/expo/inconnu")).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

fn get_ua(uri: &str, ua: &str, accept: &str) -> Request<Body> {
    Request::get(uri).header("user-agent", ua).header("accept", accept).body(Body::empty()).unwrap()
}

fn post_form(uri: &str, corps: &str, ip: &str) -> Request<Body> {
    Request::post(uri)
        .header("user-agent", "curl/8.5.0")
        .header("accept", "*/*")
        .header("content-type", "application/x-www-form-urlencoded")
        .header("x-real-ip", ip)
        .body(Body::from(corps.to_string()))
        .unwrap()
}

const CURL: &str = "curl/8.5.0";
const NAV: &str = "Mozilla/5.0 (Windows NT 10.0) Chrome/140";
const ACCEPT_NAV: &str = "text/html,application/xhtml+xml,*/*;q=0.8";

#[tokio::test]
async fn racine_curl_texte() {
    let app = test_app("racine-curl");
    let (st, h, corps) = envoyer(&app, get_ua("/", CURL, "*/*")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(h["content-type"].to_str().unwrap().starts_with("text/plain; charset=utf-8"));
    assert!(h["vary"].to_str().unwrap().contains("User-Agent"));
    assert!(!corps.contains("<html") && corps.contains("/futur"), "{corps}");
}

#[tokio::test]
async fn miroir_curl_texte_et_navigateur_html() {
    let app = test_app("miroir");
    let (st, _, corps) = envoyer(&app, get_ua("/miroir", CURL, "*/*")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(corps.contains("Le temps presse") && !corps.contains("<html"), "{corps}");
    let (st, _, corps) = envoyer(&app, get_ua("/miroir", NAV, ACCEPT_NAV)).await;
    assert_eq!(st, StatusCode::OK);
    assert!(corps.contains("<html"), "{corps}");
}

#[tokio::test]
async fn racine_navigateur_html() {
    let app = test_app("racine-nav");
    let (st, h, corps) = envoyer(&app, get_ua("/", NAV, ACCEPT_NAV)).await;
    assert_eq!(st, StatusCode::OK);
    assert!(corps.contains("<html"));
    assert!(h["vary"].to_str().unwrap().contains("Accept"));
}

#[tokio::test]
async fn asset_avec_accept_etoile() {
    let app = test_app("asset");
    let (st, h, corps) = envoyer(&app, get_ua("/test-asset.js", NAV, "*/*")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(corps.contains("console.log('asset')"));
    assert_eq!(h["cache-control"], "no-cache", "a new deploy must reach returning visitors");
}

#[tokio::test]
async fn inconnu_curl_404_texte() {
    let app = test_app("inconnu-curl");
    let (st, h, corps) = envoyer(&app, get_ua("/nulle-part", CURL, "*/*")).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert!(h["content-type"].to_str().unwrap().starts_with("text/plain"));
    assert!(corps.contains("n'existe pas"));
}

#[tokio::test]
async fn inconnu_navigateur_index() {
    let app = test_app("inconnu-nav");
    let (st, _, corps) = envoyer(&app, get_ua("/futur/2031", NAV, ACCEPT_NAV)).await;
    assert_eq!(st, StatusCode::OK);
    assert!(corps.contains("<html"));
    let (st, _, corps) = envoyer(&app, get_ua("/une/route/du/site", NAV, ACCEPT_NAV)).await;
    assert_eq!(st, StatusCode::OK);
    assert!(corps.contains("<html"));
}

#[tokio::test]
async fn vote_form_curl() {
    let app = test_app("vote-form");
    let (st, _, corps) = envoyer(&app, post_form("/futur/2031", "choix= A ", "7.7.7.1")).await;
    assert_eq!(st, StatusCode::OK, "{corps}");
    assert!(corps.contains("Vote enregistré"));
}

#[tokio::test]
async fn vote_form_sans_choix() {
    let app = test_app("vote-vide");
    let (st, _, corps) = envoyer(&app, post_form("/futur/2031", "", "7.7.7.2")).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert!(corps.contains("choix=a"));
}

#[tokio::test]
async fn vote_visible_api_apres_curl() {
    let app = test_app("deux-cotes");
    let avant = votes_option(&app, 2046, "c").await;
    let (st, _, _) = envoyer(&app, post_form("/futur/2046", "choix=c", "7.7.7.3")).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(votes_option(&app, 2046, "c").await, avant + 1);
}

#[tokio::test]
async fn annee_non_numerique_404() {
    let app = test_app("abc");
    let (st, _, corps) = envoyer(&app, get_ua("/futur/abc", CURL, "*/*")).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert!(!corps.contains("<html"));
}

#[tokio::test]
async fn toutes_les_pages_curl_repondent() {
    let app = test_app("pages");
    for uri in ["/passe", "/futur", "/futur/2041", "/futur/bilan", "/musee", "/expo/graphene-eau-2036", "/expo/crispr-2012"] {
        let (st, h, corps) = envoyer(&app, get_ua(uri, CURL, "*/*")).await;
        assert_eq!(st, StatusCode::OK, "{uri}");
        assert!(h["content-type"].to_str().unwrap().starts_with("text/plain"), "{uri}");
        assert!(!corps.contains("<html"), "{uri}");
    }
}

#[tokio::test]
async fn voyage_curl() {
    let app = test_app("voyage");
    let (st, h, corps) = envoyer(&app, get_ua("/voyage", CURL, "*/*")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(h["content-type"].to_str().unwrap().starts_with("text/plain"));
    assert!(corps.contains("Mnémosyne 2046"));
}

fn avec_encodage(mut req: Request<Body>, encodages: &str) -> Request<Body> {
    req.headers_mut().insert("accept-encoding", encodages.parse().unwrap());
    req
}

#[tokio::test]
async fn api_compressee_en_brotli() {
    let app = test_app("br");
    let (st, h, _) = envoyer(&app, avec_encodage(get("/api/futur"), "gzip, deflate, br")).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(h["content-encoding"], "br");
}

#[tokio::test]
async fn api_gzip_sans_brotli() {
    let app = test_app("gzip");
    let (_, h, _) = envoyer(&app, avec_encodage(get("/api/futur"), "gzip")).await;
    assert_eq!(h["content-encoding"], "gzip");
}

#[tokio::test]
async fn texte_curl_jamais_compresse() {
    let app = test_app("curl-compressed");
    let (st, h, corps) = envoyer(&app, avec_encodage(get_ua("/", CURL, "*/*"), "deflate, gzip, br, zstd")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(h.get("content-encoding").is_none());
    assert!(corps.contains("Mnémosyne 2046"));
}

async fn api_futur(app: &Router) -> Value {
    let (_, _, corps) = envoyer(app, get("/api/futur")).await;
    serde_json::from_str(&corps).unwrap()
}

#[tokio::test]
async fn vote_curl_apparait_dans_derniers_votes() {
    let app = test_app("journal-curl");
    envoyer(&app, post_form("/futur/2036", "choix=c", "7.7.7.1")).await;
    let d = &api_futur(&app).await["derniers_votes"][0];
    assert_eq!((d["annee"].as_u64(), d["lettre"].as_str(), d["source"].as_str()), (Some(2036), Some("c"), Some("terminal")));
    assert!(d["il_y_a_s"].as_u64().unwrap() < 5);
}

#[tokio::test]
async fn vote_du_site_apparait_comme_site() {
    let app = test_app("journal-site");
    envoyer(&app, post_json("/api/futur/2031", r#"{"choix":"b"}"#, "7.7.7.2")).await;
    assert_eq!(api_futur(&app).await["derniers_votes"][0]["source"], "site");
}

#[tokio::test]
async fn vote_api_revele_le_chemin_choisi() {
    let app = test_app("revele");
    // An option that stays behind the leader even with one more vote, so its chemin can only come from the reveal.
    let f = api_futur(&app).await;
    let (annee, lettre) = f["etapes"]
        .as_array()
        .unwrap()
        .iter()
        .find_map(|e| {
            let opts = e["options"].as_array().unwrap();
            let max = opts.iter().map(|o| o["votes"].as_u64().unwrap()).max().unwrap();
            opts.iter().find(|o| o["votes"].as_u64().unwrap() + 1 < max).map(|o| (e["annee"].as_u64().unwrap(), o["lettre"].as_str().unwrap().to_string()))
        })
        .expect("une option minoritaire");
    let (st, _, corps) = envoyer(&app, post_json(&format!("/api/futur/{annee}"), &format!(r#"{{"choix":"{lettre}"}}"#), "7.7.7.3")).await;
    assert_eq!(st, StatusCode::OK);
    let v: Value = serde_json::from_str(&corps).unwrap();
    let o = v["options"].as_array().unwrap().iter().find(|o| o["lettre"] == lettre.as_str()).unwrap();
    assert!(o["clarte"].as_f64().unwrap() < 1.0 && o["chemin"].is_array(), "{o}");
}

#[tokio::test]
async fn api_en_anglais_avec_lang_en() {
    let app = test_app("anglais");
    let (_, _, etape) = envoyer(&app, get("/api/futur/2031?lang=en")).await;
    assert_eq!(serde_json::from_str::<Value>(&etape).unwrap()["options"][0]["titre"], "School and work online for everyone");
    let (_, _, passe) = envoyer(&app, get("/api/passe?lang=en")).await;
    assert!(passe.contains("The touchscreen smartphone") && !passe.contains("\"en\""), "{passe}");
    let (_, _, expo) = envoyer(&app, get("/api/expo/graphene-eau-2036?lang=en")).await;
    assert!(expo.contains("Graphene makes seawater drinkable"), "{expo}");
    let (_, _, fr) = envoyer(&app, get("/api/futur/2031")).await;
    assert!(fr.contains("L'école et le travail en ligne pour tous"));
}

#[tokio::test]
async fn vote_en_anglais_et_journal_dans_la_langue_du_lecteur() {
    let app = test_app("journal-en");
    let (_, _, corps) = envoyer(&app, post_json("/api/futur/2031?lang=en", r#"{"choix":"a"}"#, "7.7.7.3")).await;
    let v: Value = serde_json::from_str(&corps).unwrap();
    assert_eq!(v["options"][0]["chemin"][0], "Learn how to learn on your own, with method");
    assert_eq!(api_futur(&app).await["derniers_votes"][0]["titre"], "L'école et le travail en ligne pour tous");
    let (_, _, en) = envoyer(&app, get("/api/futur?lang=en")).await;
    assert_eq!(serde_json::from_str::<Value>(&en).unwrap()["derniers_votes"][0]["titre"], "School and work online for everyone");
}

#[tokio::test]
async fn film_dans_le_terminal() {
    let app = test_app("film");
    let (st, h, _) = envoyer(&app, get("/film.mp4")).await;
    assert_eq!(st, StatusCode::TEMPORARY_REDIRECT);
    assert!(h["location"].to_str().unwrap().ends_with("/film.mp4"));
    for uri in ["/", "/passe", "/voyage"] {
        let (_, _, corps) = envoyer(&app, get_ua(uri, CURL, "*/*")).await;
        assert!(corps.contains("mpv --vo=tct") && corps.contains("mplayer"), "{uri}");
    }
}
