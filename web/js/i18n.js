// Langue de l'interface : français par défaut (Nuit de l'Info), anglais en option.
// L(fr, en) choisit la chaîne ; le serveur suit le même principe (cookie « lang », ?lang=…).
// Au premier chargement, on reprend la langue que le serveur a rendue (<html lang>).

const KEY = "mnemosyne-lang";
const norm = (v) => (v === "en" ? "en" : v === "fr" ? "fr" : null);
const fromUrl = norm(new URLSearchParams(location.search).get("lang"));
let saved = null;
try { saved = norm(localStorage.getItem(KEY)); } catch { /* rien */ }

export let lang = fromUrl || saved || norm(document.documentElement.lang) || "fr";
document.documentElement.lang = lang;

/** Choisit la version de la langue courante. */
export const L = (fr, en) => (lang === "en" ? en : fr);

const listeners = new Set();
export const onLang = (fn) => listeners.add(fn);

export function setLang(next) {
  next = norm(next) || "fr";
  persist(next);
  if (next === lang) return;
  lang = next;
  document.documentElement.lang = lang;
  listeners.forEach((fn) => fn(lang));
}

function persist(l) {
  try { localStorage.setItem(KEY, l); } catch { /* rien */ }
  // Le cookie permet au serveur de rendre la bonne langue au prochain chargement (SSR).
  document.cookie = `lang=${l}; path=/; max-age=31536000; SameSite=Lax`;
}
persist(lang);
