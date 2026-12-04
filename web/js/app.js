// Mnémosyne 2046 · application monopage (History API, chemins réels).
import { api, onMode, isMock } from "./api.js";
import { html, render, reducedMotion, announce } from "./ui.js";
import { L, lang, setLang, onLang } from "./i18n.js";
import { initFx } from "./fx.js";

const main = document.getElementById("main");
const root = document.documentElement;

// ---------------------------------------------------------------- Scène 3D
// Chargée à part : si WebGL manque ou que Three.js ne charge pas, le site reste complet.
const scene = {
  api: null, mode: "entree", modeOpts: {}, mem: 0.5, queue: [],
  when(fn) { if (this.api) fn(this.api); else this.queue.push(fn); },
  setMode(mode, opts = {}) { this.mode = mode; this.modeOpts = opts; this.api?.setMode(mode, opts); }
};
function webglOk() {
  try { const c = document.createElement("canvas"); return !!(window.WebGLRenderingContext && (c.getContext("webgl2") || c.getContext("webgl"))); }
  catch { return false; }
}
export const lowPower = () =>
  matchMedia("(pointer: coarse)").matches || (navigator.hardwareConcurrency || 8) <= 4 || (navigator.deviceMemory || 8) <= 4 || !!navigator.connection?.saveData;

let sceneBoot = null;
async function bootScene() {
  if (!webglOk()) { document.body.classList.add("no-webgl"); return; }
  try {
    const { createScene } = await import("./scene.js");
    scene.api = createScene(document.getElementById("scene"), { lowPower: lowPower(), reducedMotion: reducedMotion() });
    document.body.classList.add("webgl-on");
    scene.api.setMemory(scene.mem);
    scene.api.setMode(scene.mode, scene.modeOpts);
    scene.queue.splice(0).forEach((fn) => fn(scene.api));
  } catch (e) {
    console.warn("Scène 3D indisponible, version légère.", e);
    document.body.classList.add("no-webgl");
  }
}

// ---------------------------------------------------------------- Mémoire collective
let lastMem = null;
function setMemory(m) {
  const v = Math.max(0, Math.min(1, Number(m) || 0));
  // Petit « +1 % » qui s'envole de l'anneau quand la mémoire collective change.
  const d = lastMem === null ? 0 : Math.round(v * 100) - Math.round(lastMem * 100);
  lastMem = v;
  if (d && !reducedMotion()) {
    const ring = document.querySelector(".memory");
    const tag = document.createElement("span");
    tag.className = `mem-delta ${d > 0 ? "up" : "down"}`;
    tag.setAttribute("aria-hidden", "true");
    tag.textContent = `${d > 0 ? "+" : "−"}${Math.abs(d)} %`;
    ring.append(tag);
    ring.classList.remove("bump"); void ring.offsetWidth; ring.classList.add("bump");
    tag.addEventListener("animationend", () => tag.remove());
  }
  root.style.setProperty("--mem", v.toFixed(3));
  const p = Math.round(v * 100);
  document.querySelector(".memory-value").textContent = `${p} %`;
  document.querySelector(".memory").setAttribute("aria-label", L(`Mémoire collective : ${p} %. Voir mon 2046.`, `Collective memory: ${p} %. See my 2046.`));
  scene.mem = v;
  scene.api?.setMemory(v);
}
export const refreshMemory = () => api.futur().then((f) => { setMemory(f.memoire_collective); return f; }).catch(() => null);

onMode((m) => { if (m === "mock") document.querySelector(".demo-badge").hidden = false; });

// ---------------------------------------------------------------- Langue (FR par défaut, EN en option)
function applyShell() {
  document.querySelectorAll("[data-fr]").forEach((el) => (el.textContent = L(el.dataset.fr, el.dataset.en)));
  document.querySelectorAll("[data-fr-label]").forEach((el) => el.setAttribute("aria-label", L(el.dataset.frLabel, el.dataset.enLabel)));
  const t = document.querySelector("[data-lang-toggle]");
  t.dataset.current = lang;
  t.setAttribute("aria-label", L("Switch to English", "Passer en français"));
  t.setAttribute("lang", L("en", "fr"));
  document.querySelector('meta[name="description"]')?.setAttribute("content", L(
    "Le musée des réussites de l’Humanité, 2006 → 2046. Les souvenirs du futur s’effacent. Votre choix les fait vivre.",
    "The museum of Humanity’s achievements, 2006 → 2046. Memories of the future are fading. Your choice keeps them alive."));
}
document.querySelector("[data-lang-toggle]").addEventListener("click", () => setLang(lang === "en" ? "fr" : "en"));
onLang(() => {
  applyShell();
  go(location.pathname + location.search, false);
  refreshMemory();
  scene.api?.relabel?.();
  announce(L("Le musée est maintenant en français.", "The museum is now in English."));
});
applyShell();

// ---------------------------------------------------------------- Routeur
const ROUTES = [
  { re: /^\/$/, load: () => import("./pages/entree.js"), nav: null, era: "entree" },
  { re: /^\/passe\/?$/, load: () => import("./pages/passe.js"), nav: "passe", era: "passe" },
  { re: /^\/futur\/?$/, load: () => import("./pages/futur.js"), nav: "futur", era: "futur" },
  { re: /^\/futur\/bilan\/?$/, load: () => import("./pages/bilan.js"), nav: "futur", era: "futur" },
  { re: /^\/futur\/(\d{4})\/?$/, load: () => import("./pages/etape.js"), nav: "futur", era: "futur" },
  { re: /^\/musee\/?$/, load: () => import("./pages/musee.js"), nav: "musee", era: "musee", scene: true },
  { re: /^\/expo\/([^/]+)\/?$/, load: () => import("./pages/expo.js"), nav: "musee", era: "musee" },
  { re: /^\/miroir\/?$/, load: () => import("./pages/miroir.js"), nav: null, era: "futur" }
];

let cleanup = null;
let navToken = 0;

export function navigate(path, { replace = false } = {}) {
  if (path === location.pathname + location.search && !replace) return go(path, false);
  history[replace ? "replaceState" : "pushState"]({}, "", path);
  return go(path, true);
}

async function go(path, scrollTop = true) {
  const token = ++navToken;
  const url = new URL(path, location.origin);
  const route = ROUTES.find((r) => r.re.test(url.pathname));
  const params = route ? url.pathname.match(route.re).slice(1).map(decodeURIComponent) : [];

  // Premier affichage : le serveur a déjà rendu la page (SSR) ; on la remplace sans fondu ni écran de chargement.
  const fromSsr = main.hasAttribute("data-ssr");
  main.removeAttribute("data-ssr");
  if (!fromSsr && !reducedMotion() && main.childElementCount) {
    await main.animate([{ opacity: 1 }, { opacity: 0, filter: "blur(6px)" }], { duration: 180, easing: "ease-in", fill: "forwards" }).finished.catch(() => {});
  }
  if (token !== navToken) return;
  try { cleanup?.(); } catch (e) { console.warn(e); }
  cleanup = null;

  document.querySelectorAll("[data-nav]").forEach((a) => (a.dataset.nav === route?.nav ? a.setAttribute("aria-current", "page") : a.removeAttribute("aria-current")));
  document.body.dataset.era = route?.era || "futur";
  document.body.dataset.route = route ? route.era : "404";
  main.className = "";
  if (!fromSsr) main.innerHTML = `<p class="loading">${L("Chargement des souvenirs…", "Loading memories…")}</p>`;
  if (scrollTop) window.scrollTo(0, 0);
  main.getAnimations().forEach((a) => a.cancel());

  let title = "Mnémosyne 2046";
  try {
    if (!route) throw Object.assign(new Error("404"), { status: 404 });
    const mod = await route.load();
    if (route.scene && !reducedMotion()) await (sceneBoot ||= bootScene()); // three.js n'est chargé que pour le couloir 3D
    const view = document.createElement("div");
    const res = (await mod.default({ el: view, params, navigate, scene, refreshMemory, lowPower: lowPower(), hasWebGL: () => !!scene.api, isStale: () => token !== navToken })) || {};
    if (token !== navToken) { res.cleanup?.(); return; }
    main.replaceChildren(view);
    cleanup = res.cleanup || null;
    if (res.title) title = route.era === "entree" ? res.title : `${res.title} · Mnémosyne 2046`; // le musée n'apparaît qu'après le film
    res.ready?.();
  } catch (e) {
    if (token !== navToken) return;
    console.error(e);
    scene.setMode("futur");
    const notFound = e.status === 404;
    render(main, html`<section class="page"><div class="page-head">
      <p class="kicker">${notFound ? L("Erreur 404", "Error 404") : L("Souvenir inaccessible", "Memory unreachable")}</p>
      <h1 tabindex="-1">${notFound ? L("Ce souvenir n’existe pas.", "This memory does not exist.") : L("Ce souvenir n’a pas pu être chargé.", "This memory could not be loaded.")}</h1>
      <p class="lede">${notFound ? L("Ni dans le passé, ni dans les futurs possibles.", "Not in the past, nor in any possible future.") : L("Le serveur ne répond pas pour l’instant. Réessayez dans un instant.", "The server is not responding right now. Try again in a moment.")}</p></div>
      <div class="btn-row"><a class="btn btn-primary" href="/musee">${L("Retour au musée", "Back to the museum")}</a>${notFound ? "" : html`<button class="btn btn-ghost" type="button" data-retry>${L("Réessayer", "Try again")}</button>`}</div></section>`);
    main.querySelector("[data-retry]")?.addEventListener("click", () => go(location.pathname));
    title = notFound ? `${L("Introuvable", "Not found")} · Mnémosyne 2046` : title;
  }
  document.title = title;
  if (!fromSsr && !reducedMotion()) main.animate([{ opacity: 0, transform: "translateY(10px)" }, { opacity: 1, transform: "none" }], { duration: 420, easing: "cubic-bezier(.2,.7,.2,1)" });
  const h1 = main.querySelector("h1");
  if (h1 && performance.now() > 1500) { h1.setAttribute("tabindex", "-1"); h1.focus({ preventScroll: true }); }
}

// Liens internes : pas de rechargement.
document.addEventListener("click", (e) => {
  if (e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
  const a = e.target.closest("a[href]");
  if (!a || a.target || a.hasAttribute("download")) return;
  const href = a.getAttribute("href");
  if (!href.startsWith("/") || href.startsWith("//") || href.startsWith("/api/")) return;
  e.preventDefault();
  navigate(href);
});
window.addEventListener("popstate", () => go(location.pathname + location.search, false));

// ---------------------------------------------------------------- Démarrage
const startPath = location.pathname + location.search;
initFx(main);
go(startPath, false);
refreshMemory();
if (location.pathname !== "/") announce(L("Mnémosyne 2046, le musée des souvenirs du futur.", "Mnémosyne 2046, the museum of memories from the future."));
export { isMock };
