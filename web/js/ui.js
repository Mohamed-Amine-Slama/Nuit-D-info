// Petits utilitaires d'affichage partagés par toutes les pages.
import { L } from "./i18n.js";

const ESC = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" };
export const esc = (v) => String(v ?? "").replace(/[&<>"']/g, (c) => ESC[c]);

/** Gabarit HTML : chaque valeur interpolée est échappée, sauf si elle vient de raw(). */
export function html(strings, ...values) {
  let out = "";
  strings.forEach((s, i) => {
    out += s;
    if (i < values.length) {
      const v = values[i];
      if (Array.isArray(v)) out += v.map((x) => (x && x.__raw !== undefined ? x.__raw : esc(x))).join("");
      else if (v && v.__raw !== undefined) out += v.__raw;
      else if (v === false || v === null || v === undefined) out += "";
      else out += esc(v);
    }
  });
  return { __raw: out };
}
export const raw = (s) => ({ __raw: s });
export const render = (el, tpl) => { el.innerHTML = tpl.__raw; return el; };

export const WINGS = {
  innovation: { get label() { return "Innovation"; }, color: "#3C6E9F", hex: 0x7aa6d6 },
  decouverte: { get label() { return L("Découverte", "Discovery"); }, color: "#7A5BB0", hex: 0xa58bd0 },
  aventure: { get label() { return L("Aventure", "Adventure"); }, color: "#B86E2A", hex: 0xd8964a }
};
export const LANES = ["innovation", "decouverte", "aventure"];
export const YEARS = [2031, 2036, 2041, 2046];

const ICONS = {
  innovation: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" aria-hidden="true"><path d="M13 2 4 14h7l-1 8 9-12h-7l1-8z"/></svg>',
  decouverte: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><circle cx="12" cy="12" r="4.5"/><ellipse cx="12" cy="12" rx="10.5" ry="3.6" transform="rotate(-22 12 12)"/></svg>',
  aventure: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" aria-hidden="true"><path d="M2 20 9 7l4 7 2.5-3.5L22 20z"/><path d="M9 7V3l3 1.5L9 6"/></svg>'
};
export const icon = (aile) => raw(ICONS[aile] || ICONS.innovation);
export const wingTag = (aile) => html`<span class="wing" data-aile="${aile}">${icon(aile)}${WINGS[aile]?.label || aile}</span>`;

/** Les photos sont sur Cloudflare R2 (bucket mnemosyne-2046-img) ; le contrat donne /img/<fichier>, on n'en garde que le nom.
 *  Les futurs n'ont pas de photo : aucune requête n'est faite pour eux. */
export const IMG_BASE = "https://pub-0b8ba08cf2734622bf6403b322e68d97.r2.dev/";
export const imgOf = (item) => (item.image ? IMG_BASE + item.image.split("/").pop() : null);
export const photo = (item, cls = "") => {
  const src = imgOf(item);
  return src ? html`<figure class="photo ${cls} ${isFuture(item) ? "fading" : "print"}" ${isFuture(item) ? raw(`style="--clarte:${Number(item.clarte)}"`) : ""}>
  <img src="${src}" alt="" loading="lazy" decoding="async" width="1200" height="800" onerror="this.parentNode.remove()"></figure>` : "";
};
let creditsP;
export const credits = () => (creditsP ||= fetch("/img/credits.json").then((r) => (r.ok ? r.json() : {})).catch(() => ({})));

export const pct = (x) => Math.round((Number(x) || 0) * 100);
export const isFuture = (e) => e && typeof e.lettre === "string";
/** État du souvenir, d'après clarte (jamais d'après le texte) : les mêmes mots qu'au terminal (etat_souvenir). */
export const fadeLabel = (clarte) => (clarte >= 1
  ? L("Souvenir net : c’est l’avenir le plus choisi", "Clear memory: the most chosen future")
  : L(`Souvenir effacé à ${Math.max(1, 100 - pct(clarte))} %`, `Memory ${Math.max(1, 100 - pct(clarte))} % faded`));
/** En tête = souvenir net (clarte 1). Avoir un chemin ne suffit pas : juste après un vote, l'option choisie a aussi le sien. */
export const isLead = (o) => Number(o.clarte) >= 1;
export const leaderOf = (step) => step.options.find(isLead) || [...step.options].sort((a, b) => b.votes - a.votes)[0];

export const reducedMotion = () => window.matchMedia("(prefers-reduced-motion: reduce)").matches;

let announceTimer;
export function announce(msg) {
  const el = document.getElementById("announcer");
  if (!el) return;
  el.textContent = "";
  clearTimeout(announceTimer);
  announceTimer = setTimeout(() => { el.textContent = msg; }, 60);
}

/** Chemin révélé (3 étapes) */
export const cheminBlock = (chemin, titre = L("LE CHEMIN · DÈS 2026", "THE PATH · STARTING 2026")) =>
  Array.isArray(chemin) && chemin.length
    ? html`<section class="chemin" aria-label="${L("Le chemin : ce qu’on peut commencer dès 2026", "The path: what we can start doing in 2026")}"><h3>${titre}</h3><ol>${chemin.map((c) => html`<li>${c}</li>`)}</ol></section>`
    : raw("");

/** La dernière porte (fin du bilan, bas du musée) : elle mène au miroir ; ?entrer = ce clic l'a déjà ouverte. */
export const porte = () => html`<a class="porte porte-lien" href="/miroir?entrer">
  <span class="porte-kicker">${L("Salle 2046 · Dernière porte", "Room 2046 · Last door")}</span>
  <span class="porte-inscription">${L("Découvrez la plus grande réussite de 2046.", "Discover the greatest achievement of 2046.")}</span>
  <span class="porte-cta">${L("Entrer", "Enter")} →</span><span class="poignee" aria-hidden="true"></span>
</a>`;

export const votesLabel = (n) => `${n} vote${n > 1 ? "s" : ""}`;

// ---------------------------------------------------------------- Registre des derniers votes
// Un vote fait avec curl apparaît ici en quelques secondes : c'est la preuve, côté site, du vote fait au terminal.
let derniers = [];
const ilYa = (s) => {
  const [n, u] = s < 60 ? [s, "s"] : s < 3600 ? [Math.floor(s / 60), "min"] : s < 86400 ? [Math.floor(s / 3600), "h"] : [Math.floor(s / 86400), L("j", "d")];
  return L(`il y a ${n} ${u}`, `${n} ${u} ago`);
};
const ligneVote = (v) => html`<li class="${v.il_y_a_s < 5 ? "fresh" : ""}"><span class="muted">${ilYa(v.il_y_a_s)}</span> · <span class="src">${v.source === "terminal" ? L("depuis un terminal", "from a terminal") : L("depuis le site", "from the website")}</span> · <b>${v.annee}</b> → ${v.titre}</li>`;
const lignesVotes = () => (derniers.length
  ? html`${derniers.slice(0, 5).map(ligneVote)}`
  : html`<li class="muted">${L("Aucun vote récent : le vôtre sera le premier.", "No recent votes: yours will be the first.")}</li>`);
export const registre = () => html`<section class="registre" aria-labelledby="registre-titre"><h2 class="kicker" id="registre-titre">${L("Derniers votes", "Latest votes")}</h2><ol data-registre>${lignesVotes()}</ol></section>`;

/** Remplit [data-registre] (avec `premier` s'il est fourni) puis le rafraîchit toutes les 5 s quand l'onglet est visible.
 *  refreshMemory() lit déjà /api/futur pour l'anneau de mémoire : une seule requête sert aux deux. */
export function suivreRegistre(el, refreshMemory, premier) {
  const remplir = (f) => {
    if (!f) return;
    derniers = f.derniers_votes || [];
    const ol = el.querySelector("[data-registre]");
    if (ol) ol.innerHTML = lignesVotes().__raw;
  };
  const maj = () => refreshMemory().then(remplir);
  if (premier) remplir(premier); else maj();
  const id = setInterval(() => { if (!document.hidden) maj(); }, 5000);
  return { stop: () => clearInterval(id), maj };
}

// ---------------------------------------------------------------- Texte effacé animé
// Les caractères sont EXACTEMENT ceux de texte_efface : on ne fait qu'envelopper les blocs ░▒▓█
// (pixels morts qui grésillent) et, après un vote, marquer les lettres qui reviennent (prev = ancien texte)
// ou qui s'effacent. Aucun caractère n'est ajouté, retiré ni changé.
const BLOCKS = new Set(["░", "▒", "▓", "█"]);
export function effaceHTML(text, prev) {
  const now = Array.from(String(text ?? ""));
  const old = prev ? Array.from(String(prev)) : null;
  const same = old && old.length === now.length;
  let out = "", k = 0;
  now.forEach((c, i) => {
    const was = same ? old[i] : undefined;
    if (BLOCKS.has(c)) out += `<span class="g b${"░▒▓█".indexOf(c) + 1}${was !== undefined && !BLOCKS.has(was) ? " dk" : ""}" style="--k:${k++ % 40}">${c}</span>`;
    else if (was !== undefined && BLOCKS.has(was)) out += `<span class="rs" style="--k:${k++ % 40}">${esc(c)}</span>`;
    else out += esc(c);
  });
  return raw(out);
}
/** Nombre de lettres retrouvées entre deux versions d'un texte effacé. */
export function restoredCount(text, prev) {
  const a = Array.from(String(text ?? "")), b = Array.from(String(prev ?? ""));
  if (a.length !== b.length) return 0;
  return a.reduce((n, c, i) => n + (!BLOCKS.has(c) && BLOCKS.has(b[i]) ? 1 : 0), 0);
}

// ---------------------------------------------------------------- Compteur à rouleaux (années)
export function odometer(value, from = value) {
  const to = String(value), fr = String(from).padStart(to.length, "0").slice(-to.length);
  const strip = "0123456789".split("").map((x) => `<span>${x}</span>`).join("");
  return raw(`<span class="odo" aria-hidden="true">${[...to].map((d, i) =>
    `<span class="odo-d"><span class="odo-s" style="--n:${fr[i]}" data-n="${d}">${strip}</span></span>`).join("")}</span>`);
}
export function setOdometer(el, value) {
  const d = [...String(value)];
  el.querySelectorAll(".odo-s").forEach((s, i) => s.style.setProperty("--n", d[i]));
}
