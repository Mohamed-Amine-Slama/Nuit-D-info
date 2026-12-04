// /passe · le film du voyage (≈ 55 s, pause, passer) : les réussites réelles 2006 → 2026 (/api/passe), puis les futurs
// entrevus en 2046 (l'option en tête de chaque année, /api/futur). Fin, comme dans le sujet : la pellicule saute, le noir,
// « Retour en 2026… », puis la visite guidée commence en 2031. Mouvement réduit : une liste, sans film ni glitch.
import { api, passeCached } from "../api.js";
import { html, render, wingTag, icon, reducedMotion, announce, odometer, setOdometer, leaderOf, imgOf, isFuture, YEARS } from "../ui.js";
import { L } from "../i18n.js";

const START = 2006, TODAY = 2026, END = 2046;
const FILM = 55000; // durée du film, partagée entre les souvenirs (4,2 s au plus chacun)
const wait = (ms) => new Promise((r) => setTimeout(r, ms));

export default async function ({ el, scene, navigate, isStale }) {
  scene.setMode("passe");
  const [passe, futur] = await Promise.all([passeCached(), api.futur()]);
  // Les futurs entrevus sont nets : l'option en tête a clarte 1, donc son texte_efface est le texte entier.
  const entrevus = futur.etapes.map(leaderOf).map((o) => ({ ...o, texte: o.texte_efface }));
  const reels = [...passe].sort((a, b) => a.annee - b.annee);
  const items = [...reels, ...entrevus];
  const PER_CARD = Math.min(4200, FILM / items.length);
  const at = (y) => (y - START) / (END - START);
  const expo = (y) => (y <= TODAY
    ? L("Exposition permanente · 2006 → 2026", "Permanent exhibition · 2006 → 2026")
    : L("Exposition éphémère · 2031 → 2046", "Temporary exhibition · 2031 → 2046"));
  const retour = [
    L("Retour en 2026. Vos souvenirs du futur s’effacent déjà.", "Back in 2026. Your memories of the future are already fading."),
    L("Le temps presse : à vous de décider lesquels survivront.", "Time is running out: you decide which ones survive.")
  ];

  const cardTpl = (p) => html`<li class="expo-card panel ${isFuture(p) ? "entrevu" : "past"}" data-aile="${p.aile}"><span class="leak" aria-hidden="true"></span>
    <div class="glyph">${icon(p.aile)}${imgOf(p) ? html`<img src="${imgOf(p)}" alt="" loading="lazy" decoding="async" onerror="this.remove()">` : ""}</div>
    <span class="y">${p.annee}</span>${wingTag(p.aile)}
    <h2>${p.titre}</h2><p>${p.texte}</p>
    <a href="/expo/${p.id}">${L("Voir l’exposition", "View the exhibit")}<span class="sr-only"> : ${p.titre}</span></a>
  </li>`;

  if (reducedMotion()) {
    render(el, html`<section class="page">
      <div class="page-head"><p class="kicker">${expo(START)}</p><h1>${L("Vingt ans de réussites.", "Twenty years of achievements.")}</h1></div>
      <ol class="passe-list">${reels.map(cardTpl)}</ol>
      <div class="c-portal" role="separator"><div class="bar"></div><p class="lbl">${L("2026 · AUJOURD’HUI", "2026 · TODAY")}</p></div>
      <div class="page-head">${retour.map((t) => html`<p class="lede">${t}</p>`)}</div>
      <div class="btn-row"><a class="btn btn-primary" href="/futur/${YEARS[0]}">${L("Commencer la visite guidée", "Start the guided tour")}</a><a class="btn btn-ghost" href="/musee">${L("Le musée", "The museum")}</a></div>
    </section>`);
    return { title: L("Le passé", "The past") };
  }

  render(el, html`<section class="passe" aria-labelledby="passe-h">
    <div class="passe-bar">
      <div>
        <h1 id="passe-h" class="kicker gold" data-expo>${expo(START)}</h1>
        <p class="passe-year" aria-hidden="true" data-year>${odometer(START)}</p>
      </div>
      <div class="passe-controls">
        <span class="passe-count mono" aria-hidden="true" data-count-film>01 / ${String(items.length).padStart(2, "0")}</span>
        <button class="btn btn-ghost" type="button" data-pause aria-pressed="false">${L("Pause", "Pause")}</button>
        <button class="btn btn-gold" type="button" data-skip>${L("Passer le film", "Skip the film")}</button>
      </div>
    </div>
    <div class="passe-stage"><ol class="passe-track" data-track>${items.map(cardTpl)}</ol></div>
    <div class="timeline" aria-hidden="true"><div class="timeline-axis" data-axis>
      <div class="timeline-fill"></div>
      ${[2006, 2016, 2026, 2036, 2046].map((y) => html`<span class="tick ${y === TODAY ? "today" : ""}" style="left:${at(y) * 100}%">${y}</span>`)}
      ${items.map((p) => html`<span class="tick dot" style="left:${at(p.annee) * 100}%"></span>`)}
    </div></div>
    <div class="coupure">${retour.map((t) => html`<p>${t}</p>`)}</div>
  </section>`);

  const section = el.querySelector(".passe");
  const track = el.querySelector("[data-track]");
  const cards = [...track.children];
  const expoEl = el.querySelector("[data-expo]");
  const yearEl = el.querySelector("[data-year]");
  const countEl = el.querySelector("[data-count-film]");
  const axis = el.querySelector("[data-axis]");
  const pauseBtn = el.querySelector("[data-pause]");

  let i = -1, elapsed = 0, last = performance.now(), paused = false, raf = 0, done = false, shownYear = START;
  const total = items.length * PER_CARD + 1500;

  function show(n) {
    i = n;
    cards.forEach((c, k) => { c.classList.toggle("on", k === n); c.classList.toggle("seen", k < n); c.inert = k !== n; });
    const c = cards[n];
    track.style.transform = `translateX(${-(c.offsetLeft - cards[0].offsetLeft)}px)`;
    countEl.textContent = `${String(n + 1).padStart(2, "0")} / ${String(items.length).padStart(2, "0")}`;
    expoEl.textContent = expo(items[n].annee);
    announce(`${items[n].annee} : ${items[n].titre}`);
  }
  // La pellicule saute, le noir tombe (en-tête compris), les deux phrases restent quelques secondes, puis 2031.
  async function finish() {
    if (done) return;
    done = true;
    cancelAnimationFrame(raf);
    cards.forEach((c) => (c.inert = true));
    section.classList.add("glitch");
    await wait(900);
    if (isStale()) return;
    document.body.classList.add("noir");
    await wait(1000);
    if (isStale()) return;
    section.classList.add("retour");
    announce(retour.join(" "));
    await wait(4500);
    if (!isStale()) navigate(`/futur/${YEARS[0]}`);
  }
  function tick(now) {
    raf = requestAnimationFrame(tick);
    if (!paused) elapsed += Math.max(0, now - last);
    last = now;
    const n = Math.min(items.length - 1, Math.floor(elapsed / PER_CARD));
    if (n !== i) show(n);
    // L'année défile doucement vers celle du souvenir en cours.
    const from = n ? items[n - 1].annee : START, to = items[n].annee;
    const k = Math.min(1, (elapsed - n * PER_CARD) / 900);
    const y = Math.round(from + (to - from) * k);
    if (y !== shownYear) { shownYear = y; setOdometer(yearEl, y); }
    axis.style.setProperty("--p", at(from + (to - from) * k));
    if (elapsed >= total) finish();
  }

  const togglePause = () => {
    paused = !paused;
    pauseBtn.textContent = paused ? L("Reprendre", "Resume") : L("Pause", "Pause");
    pauseBtn.setAttribute("aria-pressed", String(paused));
    section.classList.toggle("paused", paused);
  };
  pauseBtn.addEventListener("click", togglePause);
  el.querySelector("[data-skip]").addEventListener("click", finish);
  const onKey = (e) => {
    if (e.key === "Escape") finish();
    if (e.key === " " && !done && !e.target.closest("button, a, input")) { e.preventDefault(); togglePause(); }
  };
  addEventListener("keydown", onKey);

  return {
    title: L("Le passé", "The past"),
    ready() { last = performance.now(); raf = requestAnimationFrame(tick); },
    cleanup() { cancelAnimationFrame(raf); removeEventListener("keydown", onKey); document.body.classList.remove("noir"); }
  };
}
