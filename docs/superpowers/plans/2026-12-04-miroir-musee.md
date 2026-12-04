# Mirror ending and paper Musée — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** add the last door « Découvrez la plus grande réussite de 2046 » that opens on a symbolic mirror (site + curl), make « Le temps presse » visible, and bring /musee into the paper-archive look.

**Architecture:** a new path `/miroir` served like every other page (browser → index.html + SPA page module, curl → a text screen from `ecrans.rs`). Doors are links to `/miroir` placed at the end of the bilan and the Musée list. The Musée keeps its data and routes; only its default view, card markup classes and colours change.

**Tech Stack:** Rust (axum) server, plain ES modules + CSS front-end, Three.js for the optional 3D corridor.

**Spec:** `docs/superpowers/specs/2026-12-04-miroir-musee-design.md`

## Global Constraints

- No camera, no new API field, no new dependency, no change to votes or content.
- Every visible string goes through `L(fr, en)`; French by default.
- Terminal screens: 80 columns max (`verifie`), no HTML.
- Reduced motion: no door swing, no reflection animation; same content.
- Edit shared files with targeted edits only (other sessions work in this repo).

## Review Focus

- A visitor who opens `/miroir` with no votes (direct link, other browser): the mirror still reads well, no « undefined ». Test: Task 2 step 5 with empty localStorage.
- Keyboard only: the door opens with Enter/Space, focus lands on the mirror heading. Test: Task 2 step 5.
- English: every mirror line switches with the FR/EN toggle. Test: Task 2 step 5.
- curl `/miroir` stays within 80 columns. Test: Task 1 step 1 (`verifie(&miroir(BASE))`).
- 390 px phone width: door and mirror fit without horizontal scroll. Test: Task 2 step 5 / Task 3 step 3.

---

### Task 1: curl screen and route `/miroir`, « Le temps presse » in curl

**Files:**
- Modify: `src/terminal/ecrans.rs` (new `pub fn miroir(base: &str) -> Vec<String>`; add `("/miroir", …)` to `commandes`; « Le temps presse. » at the end of `voyage`)
- Modify: `src/pages.rs` (`.route("/miroir", get(miroir))`, handler using `page(..., |b| texte(StatusCode::OK, ecrans::miroir(b)))`)
- Test: `src/terminal/ecrans.rs` tests, `tests/routes.rs`

**Interfaces:** Produces `ecrans::miroir(base: &str) -> Vec<String>`; path `/miroir`.

- [ ] **Step 1: Failing tests** — in `tous_les_ecrans_80_colonnes` add `verifie(&miroir(BASE));`; new `miroir_contenu` asserting the text contains « DÉCOUVREZ LA PLUS GRANDE RÉUSSITE DE 2046 », « Vous. », « Nous sommes en 2026. Le temps presse. », « La technologie est un outil »; in `tests/routes.rs` new `miroir_curl_texte`: GET `/miroir` with UA `curl/8` → 200, body contains « Le temps presse ».
- [ ] **Step 2: Run** `cargo test miroir` → FAIL (function/route missing).
- [ ] **Step 3: Implement** the screen (door box, mirror box with « Vous. », the why, 2026 line, tool/actor line, next commands) and the route.
- [ ] **Step 4: Run** `cargo test` → all pass.

### Task 2: the `/miroir` page, doors, « Le temps presse » on the site

**Files:**
- Create: `web/js/pages/miroir.js` (page contract: `export default async function ({ el, scene, isStale }) → { title }`)
- Modify: `web/js/app.js` (route `{ re: /^\/miroir\/?$/, load: () => import("./pages/miroir.js"), nav: null, era: "futur" }`)
- Modify: `web/js/ui.js` (`export const porte = () => html` link to `/miroir` with the inscription — reused by bilan and musée)
- Modify: `web/js/pages/bilan.js` (door replaces the end panel when every step is voted), `web/js/pages/musee.js` (door after the list)
- Modify: `web/js/pages/passe.js` (second ending line becomes « Le temps presse. À vous de décider lesquels survivront. »)
- Modify: `web/css/style.css` (door, mirror, label; reduced-motion rules)

- [ ] **Step 1:** `porte()` in ui.js; doors in bilan.js and musee.js.
- [ ] **Step 2:** miroir.js: door with « Entrer » button → `.open` class → mirror section (heading « Vous. », label « 2046 · L'être humain · Inv. 2046-Vous », reflections = visitor's choices `En {annee} : {titre}` from `votes.all()` + `api.futur()`, fallback line when none), then the message block; focus heading after opening.
- [ ] **Step 3:** route in app.js; ending line in passe.js; CSS.
- [ ] **Step 4:** `cargo run --release` locally (PORT=8047).
- [ ] **Step 5: Verify in the browser:** bilan with 4 votes shows the door; door → `/miroir`; Enter opens; reflections list the 4 choices; empty localStorage shows the fallback; EN toggle; reduced motion; 390 px; no console errors.

### Task 3: paper Musée

**Files:** `web/js/pages/musee.js`, `web/css/style.css`, `web/js/scene.js`

- [ ] **Step 1:** default view `liste` unless the visitor picked 3D; cards get the archive-card look (tape, `Inv. {annee}-{A|B|C}` mono number, slight alternating tilt); empty cells lose their dashed boxes.
- [ ] **Step 2:** 3D colours to paper: fog/clear colour cream, grid in ink, panel textures ink on cream, no additive glow on light ground; `body:has(.musee3d)` stays light.
- [ ] **Step 3: Verify:** screenshots of list (desktop + 390 px) and 3D; no console errors.

### Task 4: ship

- [ ] `cargo test`; full browser journey; `railway up` (explicit project/env/service ids); poll to SUCCESS; verify live `/miroir` (browser + curl).
