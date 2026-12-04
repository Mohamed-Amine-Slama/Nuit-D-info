// /passe · court film animé 2006 → 2026 (≤ 60 s, pause, passer), construit depuis /api/passe.
// Se termine sur le portail « 2026 · AUJOURD'HUI ». Mouvement réduit : tout est affiché d'un coup.
import { passeCached } from "../api.js";
import { html, render, wingTag, icon, reducedMotion, announce, odometer, setOdometer } from "../ui.js";
import { L } from "../i18n.js";

const START = 2006, END = 2026;
const PER_CARD = 4200; // 12 expositions × 4,2 s ≈ 50 s

export default async function ({ el, scene, isStale }) {
  scene.setMode("passe");
  const items = [...(await passeCached())].sort((a, b) => a.annee - b.annee);
  const rm = reducedMotion();
  const at = (y) => (y - START) / (END - START);
  const today = L("2026 · AUJOURD’HUI", "2026 · TODAY");

  const cardTpl = (p) => html`<li class="expo-card panel past" data-aile="${p.aile}"><span class="leak" aria-hidden="true"></span>
    <div class="glyph">${p.image ? html`<img src="${p.image}" alt="">` : icon(p.aile)}</div>
    <span class="y">${p.annee}</span>${wingTag(p.aile)}
    <h2>${p.titre}</h2><p>${p.texte}</p>
    <a href="/expo/${p.id}">${L("Voir l’exposition", "View the exhibit")}<span class="sr-only"> : ${p.titre}</span></a>
  </li>`;

  const endTpl = html`<div class="passe-end" ${rm ? "" : { __raw: 'aria-hidden="true"' }} data-end>
    <div>
      <div class="portal"><p class="portal-text">2026<br>· ${L("AUJOURD’HUI", "TODAY")} ·</p></div>
      <p>${L("Puis on nous a montré 2046. Ces souvenirs s’effacent déjà.", "Then we were shown 2046. Those memories are already fading.")}</p>
      <a class="btn btn-primary" href="/futur" data-suite>${L("Imaginer la suite", "Imagine what comes next")}</a>
    </div>
  </div>`;

  if (rm) {
    render(el, html`<section class="page">
      <div class="page-head"><p class="kicker gold">${L("Le passé · 2006 → 2026", "The past · 2006 → 2026")}</p><h1>${L("Vingt ans de réussites.", "Twenty years of achievements.")}</h1>
      <p class="lede">${L("Douze souvenirs, avant 2026.", "Twelve memories, before 2026.")}</p></div>
      <ol class="passe-list">${items.map(cardTpl)}</ol>
      <div class="c-portal" role="separator"><div class="bar"></div><p class="lbl">${today}</p></div>
      <div class="btn-row"><a class="btn btn-primary" href="/futur">${L("Imaginer la suite", "Imagine what comes next")}</a><a class="btn btn-ghost" href="/musee">${L("Le musée", "The museum")}</a></div>
    </section>`);
    return { title: L("Le passé", "The past") };
  }

  render(el, html`<section class="passe" aria-labelledby="passe-h">
    <div class="passe-bar">
      <div>
        <h1 id="passe-h" class="kicker gold">${L("Le passé", "The past")}</h1>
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
      ${[2006, 2010, 2014, 2018, 2022, 2026].map((y) => html`<span class="tick" style="left:${at(y) * 100}%">${y}</span>`)}
      ${items.map((p) => html`<span class="tick dot" style="left:${at(p.annee) * 100}%"></span>`)}
    </div></div>
    ${endTpl}
  </section>`);

  const section = el.querySelector(".passe");
  const track = el.querySelector("[data-track]");
  const cards = [...track.children];
  const yearEl = el.querySelector("[data-year]");
  const countEl = el.querySelector("[data-count-film]");
  const axis = el.querySelector("[data-axis]");
  const pauseBtn = el.querySelector("[data-pause]");
  const end = el.querySelector("[data-end]");

  let i = -1, elapsed = 0, last = performance.now(), paused = false, raf = 0, done = false, shownYear = START;
  const total = items.length * PER_CARD + 1500;

  function show(n) {
    i = n;
    cards.forEach((c, k) => { c.classList.toggle("on", k === n); c.classList.toggle("seen", k < n); c.inert = k !== n; });
    const c = cards[n];
    track.style.transform = `translateX(${-(c.offsetLeft - cards[0].offsetLeft)}px)`;
    countEl.textContent = `${String(n + 1).padStart(2, "0")} / ${String(items.length).padStart(2, "0")}`;
    announce(`${items[n].annee} : ${items[n].titre}`);
  }
  function finish() {
    if (done) return;
    done = true;
    cancelAnimationFrame(raf);
    section.classList.add("ended");
    end.removeAttribute("aria-hidden");
    cards.forEach((c) => (c.inert = true));
    setOdometer(yearEl, END);
    axis.style.setProperty("--p", 1);
    scene.when((s) => s.pulse());
    announce(L("2026, aujourd’hui. Imaginer la suite.", "2026, today. Imagine what comes next."));
    setTimeout(() => !isStale() && el.querySelector("[data-suite]")?.focus({ preventScroll: true }), 400);
  }
  function tick(now) {
    raf = requestAnimationFrame(tick);
    if (!paused) elapsed += Math.max(0, now - last);
    last = now;
    const n = Math.min(items.length - 1, Math.floor(elapsed / PER_CARD));
    if (!items[n]) return;
    if (n !== i) show(n);
    // L'année défile doucement vers celle de l'exposition en cours.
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
    cleanup() { cancelAnimationFrame(raf); removeEventListener("keydown", onKey); }
  };
}
