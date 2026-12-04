// Accès à l'API du serveur Rust (contrat inchangé ; ?lang=en en option pour les textes anglais).
import { lang } from "./i18n.js";
// Si le serveur ne répond pas (ou renvoie autre chose que du JSON), on bascule
// sur les fichiers de démonstration web/mock/*.json, aux formes identiques.

export class ApiError extends Error {
  constructor(status, message) { super(message); this.status = status; }
}
class NotServer extends Error {}

let mode = new URLSearchParams(location.search).has("mock") ? "mock" : "auto";
let mock = null;
const listeners = new Set();
export const onMode = (fn) => listeners.add(fn);
export const isMock = () => mode === "mock";

async function useMock() {
  if (!mock) mock = await import("./mock.js");
  if (mode !== "mock") { mode = "mock"; listeners.forEach((fn) => fn("mock")); }
  return mock;
}

async function server(path, init) {
  let res;
  const url = lang === "en" ? `${path}${path.includes("?") ? "&" : "?"}lang=en` : path;
  try { res = await fetch(url, { headers: { Accept: "application/json" }, ...init }); }
  catch { throw new NotServer(); }
  const json = (res.headers.get("content-type") || "").includes("json");
  if (!json) throw new NotServer();
  const body = await res.json().catch(() => null);
  if (!res.ok) throw new ApiError(res.status, (body && (body.erreur || body.error || body.message)) || `Erreur ${res.status}`);
  if (mode === "auto") mode = "server";
  return body;
}

async function call(path, init, mockFn) {
  if (mode !== "mock") {
    try { return await server(path, init); }
    catch (e) { if (!(e instanceof NotServer) || mode === "server") throw e; }
  }
  const m = await useMock();
  return mockFn(m);
}

export const api = {
  passe: () => call("/api/passe", undefined, (m) => m.passe()),
  futur: () => call("/api/futur", undefined, (m) => m.futur()),
  etape: (annee) => call(`/api/futur/${annee}`, undefined, (m) => m.etape(annee)),
  voter: (annee, choix) => call(`/api/futur/${annee}`, {
    method: "POST", headers: { "Content-Type": "application/json", Accept: "application/json" }, body: JSON.stringify({ choix })
  }, (m) => m.voter(annee, choix)),
  expo: (id) => call(`/api/expo/${encodeURIComponent(id)}`, undefined, (m) => m.expo(id))
};

// Petit cache de lecture pour éviter de recharger le passé à chaque page.
const passeCache = {};
export const passeCached = () => (passeCache[lang] ||= api.passe().catch((e) => { passeCache[lang] = null; throw e; }));

// ---- Votes du visiteur : localStorage, format { "2031": "a", ... } ----
const KEY = "mnemosyne-votes";
export const votes = {
  all() { try { return JSON.parse(localStorage.getItem(KEY)) || {}; } catch { return {}; } },
  get(annee) { return this.all()[String(annee)] || null; },
  set(annee, lettre) {
    const v = this.all(); v[String(annee)] = lettre;
    try { localStorage.setItem(KEY, JSON.stringify(v)); } catch { /* navigation privée : tant pis */ }
  }
};
