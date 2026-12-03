# Mnémosyne 2046 server and terminal version: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** a single Rust server that owns the museum's content and votes. It answers `curl` with an 80-column ANSI text version, browsers with the team's single-page app, and the app itself with the JSON API from the brief.

**Architecture:** axum serves three faces from one state:
- `/api/*` returns JSON;
- page paths (`/`, `/passe`, `/futur`, …) return either text (for curl) or `web/index.html` (for browsers), chosen from the `User-Agent` and `Accept` headers;
- every other path is served as a static file from `web/`.

Content is read once from `data/musee.json`. Votes live in memory and are written to a JSON file on each vote. Fading is computed on the server only, so the web and terminal always match.

**Tech stack:** Rust 1.99, axum 0.8, tokio, serde/serde_json, tower-http (fs), unicode-width, futures-util (streaming). Deployed as a Docker image on Railway with a volume for votes.

**Spec:** `docs/brief-equipe.md` (the team brief, including the API contract) plus the « curl-moi ça » rules quoted in Global Constraints.

## Global Constraints

- **Text responses:**
  - `Content-Type: text/plain; charset=utf-8`;
  - no HTML tags;
  - every line at most **80 display columns**, ANSI codes excluded;
  - UTF-8 encoded.
- **Speed:** every response completes in under 10 s. A streamed animation lasts **3 s at most** in total.
- **Same URL for both:** curl gets text and a browser gets `web/index.html`.
  - A request counts as terminal if its `User-Agent` starts with `curl/`, `Wget/` or `HTTPie/`, **or** its `Accept` header does not contain `text/html`.
  - Overrides: `?format=text` forces text, `?format=html` forces HTML.
  - Every page response sends `Vary: User-Agent, Accept`.
- **The static screen must be complete without animation:** animations only add lines (no cursor movement, no `\r`). The one exception is `/voyage`.
- **No authentication** anywhere.
- **API contract** exactly as in `docs/brief-equipe.md`:
  - paths `/api/passe`, `/api/futur`, `/api/futur/{annee}` (GET and POST `{"choix":"a"}`), `/api/expo/{id}`;
  - fields `id, annee, aile, titre, texte, image` and `lettre, texte_efface, votes, part, clarte, chemin`;
  - errors 400, 404 and 429.
- **Clarity:**
  - `clarte = max(0.15, votes / max_votes_of_step)`; with 0 votes in the step, `clarte = 1.0`;
  - `part = votes / total_votes_of_step`; with 0 votes, `part = 1/3`;
  - `chemin` is present only when `votes == max_votes_of_step`;
  - `memoire_collective` is the mean `clarte` of all 15 options.
- **Fading:** letters and digits are replaced by `░▒▓█`; spaces and punctuation are kept; titles are never faded.
- **Content limits:**
  - `titre` at most 40 chars, `texte` at most 280 chars, `chemin` exactly 3 items of at most 60 chars;
  - steps are 2030, 2034, 2038, 2042 and 2046, with letters `a`/`b`/`c` = ailes `innovation`/`decouverte`/`aventure` in that order;
  - past years are 2006–2026.
- **Language:** all visible text is in French.
- **Votes:**
  - Cooldown of **3 s** per (IP, year). The IP is the first `X-Forwarded-For` value, falling back to the socket address.
  - Seed votes are deterministic, 3–12 per option, applied when the votes file is missing or unreadable.
- **Settings:** environment variables `PORT` (default 3000), `DATA_PATH` (default `data/musee.json`), `VOTES_PATH` (default `data/votes.json`) and `WEB_DIR` (default `web`).
- **Single instance only** (votes are kept in memory). Shortcut: move to SQLite or Postgres if we ever run more than one replica.
- **No git commits** unless the user asks.

## Review Focus

1. **A browser fetching `/assets/app.js` with `Accept: */*`** must get the file, not a text 404. Tested in Task 7.
2. **`curl -d "choix= A "`** (spaces, uppercase) must count as `a`. A missing or invalid `choix` must give a 400 text explaining usage. Tested in Task 7.
3. **A long host name** (for example a 47-character Railway domain) must not push the command list past 80 columns. Tested in Task 6.
4. **Truncating accented or wide text** in the corridor lanes must not cut a character in half or overflow its column. Tested in Task 5.
5. **A missing or corrupt votes file at startup** must be re-seeded without crashing, and writes must be atomic (temp file + rename). Tested in Task 3.

---

## File map

| File | Responsibility |
|---|---|
| `Cargo.toml` | crate `mnemosyne` |
| `data/musee.json` | content (draft by us, the team edits it) |
| `src/main.rs` | read env, load content and votes, `axum::serve` with connect info |
| `src/lib.rs` | `pub mod`s + `AppState` + `pub fn app(state: AppState) -> Router` |
| `src/musee.rs` | content types, loading, validation, lookup |
| `src/efface.rs` | the fading algorithm |
| `src/votes.rs` | `VoteStore` (seed, persist, cooldown) and the view structs with clarity |
| `src/api.rs` | JSON handlers |
| `src/terminal/mod.rs` | client detection, ANSI, width, wrap, truncate, bar, `strip_ansi` |
| `src/terminal/ecrans.rs` | one function per screen → `Vec<String>` lines |
| `src/pages.rs` | page handlers (text or index.html), POST vote form, streaming, static fallback |
| `web/index.html` | placeholder until the team's build replaces `web/` |
| `tests/routes.rs` | integration tests through `app(...)` with `tower::ServiceExt::oneshot` |
| `Dockerfile`, `.dockerignore` | build and run image |

---

### Task 1: Scaffold, content types, draft content, validation

**Files:** Create `Cargo.toml`, `src/lib.rs`, `src/main.rs` (stub), `src/musee.rs`, `data/musee.json`

**Interfaces (Produces):**
```rust
pub enum Aile { Innovation, Decouverte, Aventure }           // serde rename_all = "lowercase"
pub struct Passe { pub id: String, pub annee: u16, pub aile: Aile, pub titre: String, pub texte: String, pub image: Option<String> }
pub struct OptionFutur { pub id: String, pub lettre: char, pub aile: Aile, pub titre: String, pub texte: String, pub chemin: Vec<String> }
pub struct Etape { pub annee: u16, pub options: Vec<OptionFutur> }
pub struct Musee { pub passe: Vec<Passe>, pub futur: Vec<Etape> }
impl Musee {
    pub fn charger(path: &Path) -> anyhow::Result<Musee>;   // parse + valider(), passe sorted by annee
    pub fn valider(&self) -> Result<(), Vec<String>>;      // every rule in Global Constraints "Content limits", ids unique across passe+futur
    pub fn etape(&self, annee: u16) -> Option<&Etape>;
    pub fn option(&self, id: &str) -> Option<(&Etape, &OptionFutur)>;
    pub fn passe_par_id(&self, id: &str) -> Option<&Passe>;
}
impl Aile { pub fn libelle(&self) -> &'static str }        // "INNOVATIONS" | "DÉCOUVERTES" | "AVENTURES HUMAINES"
```
Lengths are counted in `chars()`, not bytes.

- [ ] **Step 1:** Write `data/musee.json`:
  - 12–14 real past achievements (2006–2026, about 4 per wing, from around the world, dates from the brief's candidate list);
  - 5 steps × 3 invented, hopeful future options, each with a 3-step `chemin`;
  - all text in French and within the limits.
- [ ] **Step 2:** Write the tests in `src/musee.rs`:
  - `contenu_reel_valide`: `Musee::charger("data/musee.json")` returns Ok;
  - `futur_a_5_etapes`: years `== [2030,2034,2038,2042,2046]`;
  - `lettres_et_ailes_dans_l_ordre`: each step's options are `a/b/c` with ailes innovation/decouverte/aventure;
  - `valider_refuse_titre_trop_long`: a 41-char `titre` gives an error that mentions the id;
  - `valider_refuse_chemin_de_2`;
  - `valider_refuse_id_duplique`.
- [ ] **Step 3:** Run `cargo test musee`. Expected: FAIL (types missing).
- [ ] **Step 4:** Implement the types and functions above.
- [ ] **Step 5:** Run `cargo test musee`. Expected: PASS.

### Task 2: Fading algorithm

**Files:** Create `src/efface.rs`

**Interfaces (Produces):** `pub fn efface(id: &str, texte: &str, clarte: f64) -> String`

Algorithm (fixed, because the website shows this output too):
- for each char at index `i` (in `chars()`): if `c.is_alphanumeric()`, compute `h = fnv1a64(id bytes ++ (i as u32).to_le_bytes())` and `x = (h % 10_000) as f64 / 10_000.0`;
- keep `c` if `x < clarte`, otherwise replace it with `['░','▒','▓','█'][(h >> 32) % 4]`;
- non-alphanumerics are kept;
- `clarte` is clamped to [0, 1].

- [ ] **Step 1:** Write the tests:
  - `clarte_1_garde_tout`: `efface("x","Fusion 2034, enfin.",1.0) == "Fusion 2034, enfin."`;
  - `deterministe`: two calls give equal results;
  - `ponctuation_et_espaces_gardes`: with clarte 0.0, the output keeps `' '`, `','` and `'.'` at the same positions, and every other char is in `░▒▓█`;
  - `monotone`: every char visible at 0.4 is also visible at 0.7;
  - `meme_nombre_de_chars`: same char count as the input;
  - `environ_proportionnel`: on a 1000-letter string at 0.3, between 20% and 40% of the letters are kept.
- [ ] **Step 2:** Run `cargo test efface`. Expected: FAIL.
- [ ] **Step 3:** Implement it.
- [ ] **Step 4:** Run `cargo test efface`. Expected: PASS.

### Task 3: Vote store and computed views

**Files:** Create `src/votes.rs`

**Interfaces:**
- Consumes `Musee` and `Etape` (Task 1), and `efface` (Task 2).
- Produces:
```rust
pub struct VoteStore { /* Mutex<HashMap<String,u32>> counts, Mutex<HashMap<(IpAddr,u16),Instant>> cooldown, path: PathBuf */ }
pub enum ErreurVote { EtapeInconnue, ChoixInvalide, TropRapide }
impl VoteStore {
    pub fn ouvrir(path: PathBuf, musee: &Musee) -> VoteStore;            // load file; missing/corrupt → seed (3..=12 from fnv of id) and save
    pub fn voter(&self, musee: &Musee, annee: u16, lettre: char, ip: IpAddr) -> Result<(), ErreurVote>; // +1, atomic save (tmp + rename)
    pub fn votes(&self, id: &str) -> u32;
    pub fn vue_etape(&self, musee: &Musee, annee: u16) -> Option<EtapeVue>;
    pub fn vue_futur(&self, musee: &Musee) -> FuturVue;
}
#[derive(Serialize)] pub struct OptionVue { pub id: String, pub annee: u16, pub lettre: char, pub aile: Aile, pub titre: String,
    pub texte_efface: String, pub votes: u32, pub part: f64, pub clarte: f64, pub chemin: Option<Vec<String>> }
#[derive(Serialize)] pub struct EtapeVue { pub annee: u16, pub options: Vec<OptionVue> }
#[derive(Serialize)] pub struct FuturVue { pub memoire_collective: f64, pub etapes: Vec<EtapeVue> }
```
The cooldown is 3 s per (ip, annee) and applies only after a successful vote. Constant: `pub const COOLDOWN: Duration`.

- [ ] **Step 1:** Write the tests, using a temp dir under `std::env::temp_dir()` with a unique name:
  - `seed_si_fichier_absent`: every option gets votes in 3..=12 and the file is written;
  - `fichier_corrompu_reseed`: a file containing `"{"` re-seeds without a panic;
  - `vote_incremente_et_persiste`: after a vote, reopening the store from the same path gives +1;
  - `meneur_clarte_1_et_chemin`: the option with the most votes has `clarte == 1.0` and `chemin.is_some()`; the others have `chemin == None`;
  - `plancher_0_15`: 1 vote vs 100 gives `clarte == 0.15`;
  - `parts_somme_1`: within ±1e-9;
  - `trop_rapide`: a second vote from the same ip and year within 3 s gives `Err(TropRapide)`, while a different year is Ok;
  - `choix_invalide`: `'d'` gives `Err(ChoixInvalide)`, and year 2031 gives `Err(EtapeInconnue)`;
  - `memoire_collective_moyenne`: equals the mean of the 15 `clarte` values.
- [ ] **Step 2:** Run `cargo test votes`. Expected: FAIL.
- [ ] **Step 3:** Implement it. `vue_*` uses `efface(&opt.id, &opt.texte, clarte)` for `texte_efface`.
- [ ] **Step 4:** Run `cargo test votes`. Expected: PASS.

### Task 4: App state, JSON API, server wiring

**Files:** Create `src/api.rs`, `tests/routes.rs`. Modify `src/lib.rs` and `src/main.rs`.

**Interfaces (Produces):**
```rust
#[derive(Clone)] pub struct AppState { pub musee: Arc<Musee>, pub votes: Arc<VoteStore>, pub web_dir: PathBuf }
pub fn app(state: AppState) -> Router;   // lib.rs; routes from api.rs + pages.rs (Task 7) + fallback
pub fn ip_client(headers: &HeaderMap, peer: Option<SocketAddr>) -> IpAddr; // first X-Forwarded-For, else peer, else 127.0.0.1
```
`main.rs` serves with `into_make_service_with_connect_info::<SocketAddr>()`. Handlers take `Option<ConnectInfo<SocketAddr>>`, so tests work without connect info.

API routes:
- `GET /api/passe` → `[Passe]`;
- `GET /api/futur` → `FuturVue`;
- `GET /api/futur/{annee}` → `EtapeVue`, or 404;
- `POST /api/futur/{annee}` with `Json {choix: String}` → the updated `EtapeVue`; 400 `{"erreur":"…"}`, 404 or 429;
- `GET /api/expo/{id}` → `Passe` or `OptionVue`, or 404.

The `{annee}` segment is parsed as `u16`; anything unparseable gives 404.

- [ ] **Step 1:** Add `test_app()` to `tests/routes.rs`: a fresh state with a temp votes path. Write the tests:
  - `api_futur_forme`: the JSON has `memoire_collective` and 5 `etapes`, each with 3 options carrying every contract field;
  - `api_vote_json`: POST `{"choix":"a"}` to `/api/futur/2030` returns 200, and the option's `votes` is +1;
  - `api_vote_400`: `{"choix":"z"}` gives 400;
  - `api_vote_404`: `/api/futur/2031` gives 404;
  - `api_vote_429`: an immediate second vote with the same `X-Forwarded-For` gives 429;
  - `api_expo`: `/api/expo/<first future id>` has `texte_efface`, and an unknown id gives 404.
- [ ] **Step 2:** Run `cargo test --test routes api_`. Expected: FAIL.
- [ ] **Step 3:** Implement `api.rs`, `app()` and `main.rs`.
- [ ] **Step 4:** Run `cargo test --test routes api_`. Expected: PASS.

### Task 5: Terminal toolkit

**Files:** Create `src/terminal/mod.rs`

**Interfaces (Produces):**
```rust
pub const LARGEUR: usize = 80;
pub fn veut_texte(headers: &HeaderMap, query: Option<&str>) -> bool;   // rules in Global Constraints
pub fn couleur(code: u8, s: &str) -> String;     // "\x1b[38;5;{code}m{s}\x1b[0m"
pub fn gras(s: &str) -> String;                  // "\x1b[1m{s}\x1b[0m"
pub fn strip_ansi(s: &str) -> String;
pub fn largeur(s: &str) -> usize;                // display width of strip_ansi(s) (unicode-width)
pub fn tronque(s: &str, max: usize) -> String;   // plain text in, ends with '…' when cut, largeur ≤ max
pub fn pad(s: &str, w: usize) -> String;         // right-pad by display width (ANSI-aware)
pub fn wrap(s: &str, w: usize) -> Vec<String>;   // word wrap by display width, plain text
pub fn barre(f: f64, w: usize) -> String;        // round(f*w) '█' then '░', exactly w chars
pub fn couleur_aile(a: Aile) -> u8;              // innovation 214, decouverte 45, aventure 170
```

- [ ] **Step 1:** Write the tests:
  - `curl_detecte`: UA `curl/8.5.0` → true;
  - `navigateur_html`: UA Mozilla with Accept `text/html,…` → false;
  - `accept_etoile_sans_ua`: true;
  - `override_format`: `format=html` with a curl UA → false, `format=text` with a browser → true;
  - `largeur_accents`: `largeur("Découverte ░▒")` is 13;
  - `largeur_ignore_ansi`;
  - `tronque_accents`: `tronque("Éradication du paludisme", 10)` has largeur ≤ 10, ends with `…` and is valid UTF-8;
  - `wrap_respecte_w`: every line has largeur ≤ 30 on a 200-char French paragraph;
  - `barre_longueur`: `barre(0.37,20)` has 7 `█` and 13 `░`.
- [ ] **Step 2:** Run `cargo test terminal::`. Expected: FAIL.
- [ ] **Step 3:** Implement it.
- [ ] **Step 4:** Run `cargo test terminal::`. Expected: PASS.

### Task 6: Screens

**Files:** Create `src/terminal/ecrans.rs`

**Interfaces:**
- Consumes `Musee`, `VoteStore` views (Task 3) and the toolkit (Task 5).
- Produces functions returning `Vec<String>`, one line each without `\n`. `base` is a URL like `https://host`.
```rust
pub fn accueil(memoire: f64, base: &str) -> Vec<String>;
pub fn passe(m: &Musee, base: &str) -> Vec<String>;
pub fn futur(v: &FuturVue, base: &str) -> Vec<String>;
pub fn etape(e: &EtapeVue, base: &str) -> Vec<String>;
pub fn vote_ok(avant: &EtapeVue, apres: &EtapeVue, lettre: char, base: &str) -> Vec<String>;
pub fn erreur(titre: &str, detail: &str, base: &str) -> Vec<String>;  // 400/404/429 screens, ends with the command list
pub fn bilan(v: &FuturVue, base: &str) -> Vec<String>;
pub fn musee(m: &Musee, v: &FuturVue) -> Vec<String>;
pub fn expo_passe(p: &Passe) -> Vec<String>;
pub fn expo_futur(o: &OptionVue, base: &str) -> Vec<String>;
pub fn commandes(base: &str) -> Vec<String>;   // shared command list
```

Content each screen must have:
- **accueil:**
  - a 3–5 line block-letter "MNÉMOSYNE" banner coloured with a 256-colour gradient, plus "2046";
  - exactly the three pitch lines:
    - « De retour de 2046, on a rapporté les réussites de l'Humanité. »
    - « Mais ces souvenirs du futur s'effacent : seuls ceux qu'on choisit restent. »
    - « Un musée ouvert à toutes et tous, même sans navigateur. »
  - "Mémoire collective" with a bar and a %;
  - then `commandes`.
- **commandes:** "Base : {base}", then aligned rows `/passe`, `/futur`, `/futur/2030`, `/futur/bilan`, `/musee`, `/expo/<id>` with short French descriptions, then the full example `curl -sL -d "choix=a" {base}/futur/2030`. If that example is wider than 80, split it over two lines, with the URL on the second line.
- **passe:** a header, one block per exhibit (year in bold, a wing label in the wing's colour, the title, then wrapped text indented 7), then the line `═══ 2026 · AUJOURD'HUI ═══` (centred, 80 wide), then a hint to try `/futur`.
- **futur:** a header plus mémoire collective, then for each step its year and 3 rows: `a) titre` padded, a 20-wide bar, `NN %` and `★` for the leader.
- **etape:** the year, then per option: letter, wing label, title, bar and %, the `texte_efface` wrapped to 74 and dimmed (colour 244) when `clarte < 1`, and « Le chemin » (3 numbered lines) for the leader. Footer: the vote command for this year and the next step's path.
- **vote_ok:** `✓ Vote enregistré : {lettre}) {titre}`, then `part avant % → part après %`, then « Visible aussi sur le site : {base}/futur/{annee} », then `etape(apres)`.
- **bilan:** the leading option per step with its chemin: « Le futur que les visiteurs ont choisi ».
- **musee:** a corridor with columns year (6) + 3 lanes of 24 (`tronque`d titles):
  - past rows (several rows when two exhibits share a year and lane);
  - a centred 2026 line;
  - future rows: each title with ` NN%`, dimmed by clarity (colour 252 if clarte ≥ 0.66, 246 if ≥ 0.33, else 240).
- **expo_\*:** a small 5-line ASCII drawing per wing (lightbulb, telescope, rocket), year and wing, title, wrapped text. Future exhibits add a clarity bar, the chemin for the leader, and the vote command.

- [ ] **Step 1:** Write the tests. A helper `fn verifie(lignes: &[String])` asserts for every line that `largeur(l) <= 80`, that `strip_ansi(l)` contains no `<` followed by an ASCII letter, and that no line contains `\r`. Tests:
  - `tous_les_ecrans_80_colonnes`: runs `verifie` on every screen with the real `data/musee.json`, a fresh store and `base = "https://mnemosyne-2046-production.up.railway.app"` (47 chars);
  - `accueil_contenu`: the joined plain text contains the 3 pitch lines verbatim, "Mnémosyne 2046", "/futur" and "choix=a";
  - `etape_texte_efface_identique_api`: every option's `texte_efface` appears in the plain text of `etape` once the wrapped lines are joined with spaces;
  - `vote_ok_montre_avant_apres`: contains "→".
- [ ] **Step 2:** Run `cargo test ecrans`. Expected: FAIL.
- [ ] **Step 3:** Implement it.
- [ ] **Step 4:** Run `cargo test ecrans`. Expected: PASS. Then look at the real output with `cargo run` and `curl -s localhost:3000/...` at 80 columns.

### Task 7: Page routes (text or HTML), vote form, streaming, static fallback

**Files:** Create `src/pages.rs`. Modify `src/lib.rs` (route table and fallback), `tests/routes.rs`. Create `web/index.html` (placeholder).

**Interfaces:**
- Consumes everything above.
- Produces these routes, registered in `app()`:
  - GET `/`, `/passe`, `/futur`, `/futur/bilan`, `/futur/{annee}`, `/musee`, `/expo/{id}`, `/voyage`;
  - POST `/futur/{annee}` with `Form {choix}`;
  - a fallback.

Behaviour:
- **Text replies:** status code, the Global Constraints headers, and the lines joined with `\n` plus a final `\n`.
- **Streaming:** `/` and `/passe` stream one line every 40 ms. Total time stays at most 3 s, so for longer screens the delay shrinks to `3000 / n` ms.
- **HTML replies:** the contents of `{web_dir}/index.html`, with `Vary`.
- **POST `/futur/{annee}` from curl:**
  - trim and lowercase the first char of `choix`, then vote;
  - 200 → `vote_ok`; errors → the `erreur` screen with 400, 404 or 429;
  - the 400 detail shows `curl -sL -d "choix=a" {base}/futur/{annee}`.
- **POST from a browser:** 303 to `/futur/{annee}`.
- **Fallback:**
  - try `ServeDir(web_dir)` first;
  - on 404: text client → `erreur("Ce souvenir n'existe pas (encore).", …)` with 404; browser → index.html with 200.
- **`base`:** `X-Forwarded-Proto` (default `https`, or `http` when the host starts with `localhost` or `127.`) + `://` + `X-Forwarded-Host` or `Host`.

- [ ] **Step 1:** Write the tests in `tests/routes.rs`:
  - `racine_curl_texte`: UA `curl/8.5.0` on `/` gives 200, a content-type starting with `text/plain; charset=utf-8`, a `Vary` containing `User-Agent`, no `<html` in the body, and "/futur" in it;
  - `racine_navigateur_html`: Accept `text/html` gives a body containing `<html`;
  - `asset_avec_accept_etoile`: with a `test-asset.js` file present in the test's temp web_dir, `GET /test-asset.js` with `Accept: */*` gives 200 and the file's contents;
  - `inconnu_curl_404_texte`;
  - `inconnu_navigateur_index`;
  - `vote_form_curl`: POST `/futur/2030` with body `choix= A ` and the form content-type gives 200, and the body contains "Vote enregistré";
  - `vote_form_sans_choix`: 400, and the body contains `choix=a`;
  - `vote_visible_api_apres_curl`: after the curl vote, `/api/futur/2030` shows `votes` +1 (state visible on both sides);
  - `annee_non_numerique_404`: `/futur/abc` from curl gives 404 text.
- [ ] **Step 2:** Run `cargo test --test routes`. Expected: the new tests FAIL.
- [ ] **Step 3:** Implement `pages.rs` and the route table. Write a placeholder `web/index.html`: French, one line saying the site is under construction, plus a link to `/api/futur`.
- [ ] **Step 4:** Run `cargo test`. Expected: everything PASSES.
- [ ] **Step 5:** Manual check: `cargo run`, then `curl.exe -sL --max-time 10 http://localhost:3000` and `curl.exe -sL -d "choix=b" http://localhost:3000/futur/2034`. The output must read correctly at 80 columns, in colour.

### Task 8: Deploy

**Files:** Create `Dockerfile` (stage 1: `rust:1.99-slim`, `cargo build --release`; stage 2: `debian:bookworm-slim` with `data/`, `web/` and the binary; `ENV VOTES_PATH=/data/votes.json`; `CMD`) and `.dockerignore` (`target`, `.remember`, `docs`).

- [ ] **Step 1:** Run `docker build -t mnemosyne .`, then `docker run -p 3000:3000 mnemosyne`, then `curl -sL localhost:3000`. Expected: the home screen.
- [ ] **Step 2:** Create the Railway project and service from this folder. Attach a volume at `/data` and generate a public domain.
- [ ] **Step 3:** From another network (a phone hotspot), run `curl -sL --max-time 10 https://<domain>`. Expected: the home screen in under 10 s. A browser on the same URL gets the placeholder or the team's site.

### Task 9 (style bonus, after Task 8): `/voyage` animation

The only screen allowed to redraw in place. It streams about 2.5 s:
- a year counter 2026→2046 redrawn with `\r`;
- then the MNÉMOSYNE banner decoding from `░▒▓█` noise, top to bottom, using `\x1b[{n}A` to redraw;
- it ends with the banner fully visible and the line "→ curl -sL {base}/futur".

It is listed in `commandes` as `(animation : à voir en direct)`.

- [ ] **Step 1:** Test `voyage_termine_par_banniere`: the full body contains the plain banner lines and finishes in at most 3 s (a test with a timeout).
- [ ] **Step 2:** Implement it. Step 3: check it live in Windows Terminal at 80 columns.
