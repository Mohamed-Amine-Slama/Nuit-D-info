// MODE DÉMO UNIQUEMENT : remplace le serveur Rust tant qu'il ne tourne pas.
// Les réponses ont exactement les formes du contrat. texte_efface vient des
// fichiers web/mock/*.json (pré-calculés) : le navigateur n'efface jamais rien.
// Le recalcul des votes ci-dessous imite le serveur pour pouvoir tester le parcours.

import { ApiError } from "./api.js";
import { lang } from "./i18n.js";

// Fichiers par langue : passe.json / passe.en.json, etc. (générés depuis le serveur : tools/gen-mocks.mjs)
const load = (f) => fetch(`/mock/${f}${lang === "en" ? ".en" : ""}.json`).then((r) => { if (!r.ok) throw new ApiError(500, "Demo data missing"); return r.json(); });
const cache = {};
const dataFor = () => (cache[lang] ||= Promise.all([load("passe"), load("futur"), load("chemins")]));
const STORE = "mnemosyne-demo-votes";
const clone = (x) => JSON.parse(JSON.stringify(x));
let last = 0;

async function state() {
  const [passe, futur, chemins] = await dataFor();
  let extra = {};
  try { extra = JSON.parse(sessionStorage.getItem(STORE)) || {}; } catch { /* rien */ }
  const f = clone(futur);
  for (const step of f.etapes) {
    for (const o of step.options) o.votes += extra[o.id] || 0;
    const max = Math.max(...step.options.map((o) => o.votes));
    const tot = step.options.reduce((a, o) => a + o.votes, 0) || 1;
    for (const o of step.options) {
      o.part = Math.round((o.votes / tot) * 10000) / 10000;
      o.clarte = Math.max(0.15, Math.round((o.votes / max) * 100) / 100);
      o.chemin = o.votes === max ? chemins[o.id] : null;
    }
  }
  const all = f.etapes.flatMap((e) => e.options);
  f.memoire_collective = Math.round((all.reduce((a, o) => a + o.clarte, 0) / all.length) * 100) / 100;
  return { passe, futur: f };
}
const delay = (v) => new Promise((r) => setTimeout(() => r(v), 120));
const findStep = (f, annee) => {
  const s = f.etapes.find((e) => e.annee === Number(annee));
  if (!s) throw new ApiError(404, "Unknown year");
  return s;
};

export const passe = async () => delay((await state()).passe);
export const futur = async () => delay((await state()).futur);
export const etape = async (annee) => delay(findStep((await state()).futur, annee));
export async function voter(annee, choix) {
  if (!["a", "b", "c"].includes(choix)) throw new ApiError(400, "Invalid choice");
  const { futur: f } = await state();
  const step = findStep(f, annee);
  if (Date.now() - last < 1500) throw new ApiError(429, "Too many votes");
  last = Date.now();
  const o = step.options.find((x) => x.lettre === choix);
  let extra = {};
  try { extra = JSON.parse(sessionStorage.getItem(STORE)) || {}; } catch { /* rien */ }
  extra[o.id] = (extra[o.id] || 0) + 1;
  try { sessionStorage.setItem(STORE, JSON.stringify(extra)); } catch { /* rien */ }
  return etape(annee);
}
export async function expo(id) {
  const { passe: p, futur: f } = await state();
  const e = p.find((x) => x.id === id) || f.etapes.flatMap((s) => s.options).find((x) => x.id === id);
  if (!e) throw new ApiError(404, "Exhibit not found");
  return delay(e);
}
