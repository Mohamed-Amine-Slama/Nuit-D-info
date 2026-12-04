// /musee · le couloir complet, 2006 → 2046. Vue liste (2D, par défaut sur mobile / sans WebGL /
// mouvement réduit) et vue 3D (défilement = avancer dans le temps, HUD de plaques accessibles).
import { api, passeCached } from "../api.js";
import { html, render, wingTag, icon, WINGS, LANES, pct, fadeLabel, reducedMotion, announce, effaceHTML, photo, credits, porte } from "../ui.js";
import { L } from "../i18n.js";

const PREF = "mnemosyne-vue-musee";

export default async function ({ el, scene, navigate, refreshMemory, hasWebGL, isStale }) {
  scene.setMode("musee");
  const [passe, futur] = await Promise.all([passeCached(), api.futur()]);
  refreshMemory();

  // Lignes : une par année ayant au moins une exposition.
  const byYear = new Map();
  const put = (annee, item, past) => {
    if (!byYear.has(annee)) byYear.set(annee, { annee, past, cells: [null, null, null] });
    const row = byYear.get(annee);
    const i = LANES.indexOf(item.aile);
    if (i >= 0 && !row.cells[i]) row.cells[i] = item;
  };
  passe.forEach((p) => put(p.annee, p, true));
  futur.etapes.forEach((s) => s.options.forEach((o) => put(s.annee, o, false)));
  const rows = [...byYear.values()].sort((a, b) => a.annee - b.annee);

  const can3d = () => hasWebGL() && !reducedMotion();
  let saved = null;
  try { saved = localStorage.getItem(PREF); } catch { /* rien */ }
  // Le papier d'abord, partout : le couloir 3D seulement si le visiteur l'a choisi.
  let view = saved === "3d" && can3d() ? "3d" : "liste";
  let off = [];

  const tools = () => html`<div class="musee-tools">
    <div class="legend" aria-label="${L("Salles thématiques", "Themed rooms")}">
      <span class="muted">${L("Salles thématiques", "Themed rooms")}</span>
      ${LANES.map((a) => html`<span><i style="background:${WINGS[a].color}"></i>${WINGS[a].label}</span>`)}
    </div>
    <div class="toggle" role="group" aria-label="${L("Affichage du musée", "Museum view")}">
      <button type="button" data-view="liste" aria-pressed="${String(view === "liste")}">${L("Liste", "List")}</button>
      <button type="button" data-view="3d" aria-pressed="${String(view === "3d")}" ${can3d() ? "" : { __raw: `disabled title="${L("Vue 3D indisponible sur cet appareil", "3D view unavailable on this device")}"` }}>${L("Couloir 3D", "3D corridor")}</button>
    </div>
  </div>`;

  const inv = (annee, lettre) => html`<span class="card-letter">Inv. ${annee}-${lettre}</span>`;
  // Passé : toutes les fiches ont la même forme (photo ou, à défaut, l'emblème de la salle ; année ; titre ; deux lignes).
  const pastCard = (p, n) => html`<a class="c-card panel past" data-aile="${p.aile}" href="/expo/${p.id}">
      <div class="c-photo" aria-hidden="true">${icon(p.aile)}${photo(p, "thumb")}</div>
      <div class="card-top">${wingTag(p.aile)}${inv(p.annee, "ABCDEF"[n])}</div>
      <p class="c-year">${p.annee}</p><h3>${p.titre}</h3><p class="c-texte">${p.texte}</p></a>`;
  const card = (item, annee) => html`<a class="c-card panel ${Array.isArray(item.chemin) ? "lead" : ""}" data-aile="${item.aile}" href="/expo/${item.id}" style="--clarte:${item.clarte}">
        <div class="card-top">${wingTag(item.aile)}${inv(annee, item.lettre.toUpperCase())}</div><h4>${item.titre}</h4>
        <p class="efface fade-fx">${effaceHTML(item.texte_efface)}</p>
        <span class="stat">${pct(item.part)} % ${L("des votes", "of votes")} · ${fadeLabel(item.clarte)}</span>
        <div class="meter" aria-hidden="true"><span style="--v:${item.clarte}"></span></div></a>`;

  // Vue liste : le passé en une frise dense (pas de salles vides), puis 2026, puis les futurs, une salle par colonne.
  function listView() {
    const past = [...passe].sort((a, b) => a.annee - b.annee || LANES.indexOf(a.aile) - LANES.indexOf(b.aile));
    const rang = (i) => past.slice(0, i).filter((q) => q.annee === past[i].annee).length; // 2007-A, 2007-B…
    return html`<div class="corridor">
      <section class="c-perm" aria-labelledby="perm-h">
        <h2 class="c-section" id="perm-h"><span class="mono">2006 → 2025</span> ${L("Exposition permanente : ce qui a eu lieu", "Permanent exhibition: what happened")}</h2>
        <ol class="c-grid">${past.map((p, i) => html`<li>${pastCard(p, rang(i))}</li>`)}</ol>
      </section>
      <div class="c-portal" role="separator" aria-label="${L("2026, aujourd’hui : le point de bascule", "2026, today: the tipping point")}">
        <div class="line"><span class="mono">2026</span><div class="bar"></div></div>
        <p class="lbl">${L("Aujourd’hui", "Today")}</p>
      </div>
      <section class="c-temp" aria-labelledby="temp-h">
        <h2 class="c-section" id="temp-h"><span class="mono">2031 → 2046</span> ${L("Exposition éphémère : les futurs, effacés selon les votes", "Temporary exhibition: the futures, faded by the votes")}</h2>
        <div class="lane-heads" aria-hidden="true"><span></span>${LANES.map((a) => html`<span>${wingTag(a)}</span>`)}</div>
        ${rows.filter((r) => !r.past).map((r) => html`<section class="c-row" aria-labelledby="y-${r.annee}">
          <h3 id="y-${r.annee}">${r.annee}</h3>
          ${r.cells.map((c) => (c ? card(c, r.annee) : html`<div class="c-empty" aria-hidden="true"></div>`))}
        </section>`)}
      </section>
    </div>`;
  }

  function draw() {
    off.forEach((f) => f()); off = [];
    scene.when((s) => s.disposeCorridor?.());
    if (view === "3d" && can3d()) return draw3d();
    el.className = "";
    render(el, html`<section class="page musee-liste">
      <div class="page-head">
        <h1 data-scramble>${L("Le couloir du temps.", "The corridor of time.")}</h1>
        <p class="lede">${L("En haut, l’exposition permanente : ce qui a eu lieu. En bas, l’exposition éphémère : les futurs, effacés selon les votes.", "Above, the permanent exhibition: what happened. Below, the temporary exhibition: the futures, faded by the votes.")}</p>
      </div>
      ${tools()}
      ${listView()}
      ${porte()}
      <div class="btn-row" style="margin-top:40px"><a class="btn btn-primary" href="/futur">${L("Voter pour un futur", "Vote for a future")}</a></div>
      <details class="credits"><summary>${L("Crédits photo", "Photo credits")}</summary><ol data-credits></ol></details>
    </section>`);
    bindTools();
    credits().then((c) => {
      const ol = el.querySelector("[data-credits]");
      if (!ol) return;
      const all = [...passe, ...futur.etapes.flatMap((s) => s.options), { id: "musee-fond", titre: L("Fond : le hall du musée Kelvingrove, Glasgow", "Background: Kelvingrove museum hall, Glasgow") }];
      render(ol, html`${all.filter((x) => c[x.id]).map((x) => html`<li><b>${x.titre}</b> · ${c[x.id].auteur || "—"} · <a href="${c[x.id].source}" rel="noopener">${c[x.id].licence || L("source", "source")}</a></li>`)}`);
    });
  }

  function draw3d() {
    el.className = "musee3d";
    render(el, html`<section>
      <div class="page-head">
        <h1 data-scramble>${L("Le couloir du temps.", "The corridor of time.")}</h1>
      </div>
      ${tools()}
      <div class="stage-hit" aria-hidden="true"></div>
      <p class="hud-hint" aria-hidden="true">${L("Défilez ↓", "Scroll ↓")}</p>
      <div class="musee3d-spacer" aria-hidden="true"></div>
      <div class="hud">
        <div class="hud-year panel" aria-live="polite"><span>${L("ANNÉE", "YEAR")}</span><b data-year>—</b></div>
        <nav class="hud-plaques" aria-label="${L("Expositions de cette année", "This year’s exhibits")}" data-plaques></nav>
        <div class="hud-nav">
          <button class="btn btn-ghost" type="button" data-step="-1" aria-label="${L("Année précédente", "Previous year")}">↑ ${L("Avant", "Earlier")}</button>
          <button class="btn btn-ghost" type="button" data-step="1" aria-label="${L("Année suivante", "Next year")}">↓ ${L("Après", "Later")}</button>
        </div>
      </div>
    </section>`);
    bindTools();

    const yearEl = el.querySelector("[data-year]");
    const plaques = el.querySelector("[data-plaques]");
    const hint = el.querySelector(".hud-hint");
    let current = null;

    scene.when((s) => {
      if (isStale()) return;
      s.buildCorridor(rows, {
        onHover: (item) => {
          plaques.querySelectorAll(".plaque").forEach((p) => p.classList.toggle("hot", !!item && p.dataset.id === item.id));
          el.querySelector(".stage-hit")?.classList.toggle("hovering", !!item);
        },
        onClick: (item) => navigate(`/expo/${item.id}`)
      });
      update();
    });

    function maxScroll() { return Math.max(1, document.documentElement.scrollHeight - innerHeight); }
    function prog() { return Math.min(1, scrollY / maxScroll()); }
    function update() {
      const t = prog();
      scene.api?.setProgress(t);
      document.body.style.setProperty("--avance", t.toFixed(4)); // le hall en fond avance avec le couloir
      el.classList.toggle("scrolled", scrollY > 60);
      hint.style.opacity = scrollY > 60 ? 0 : 1;
      const row = scene.api?.yearAt?.(t) || rows[Math.round(t * (rows.length - 1))];
      if (!row || row === current) return;
      current = row;
      yearEl.textContent = row.annee;
      yearEl.parentElement.classList.toggle("past", row.past);
      plaques.innerHTML = row.cells.map((c, i) => c
        ? html`<a class="plaque panel ${row.past ? "past" : ""}" data-aile="${c.aile}" data-id="${c.id}" href="/expo/${c.id}" ${row.past ? "" : { __raw: `style="--clarte:${c.clarte}"` }}>
            ${wingTag(c.aile)}<b>${c.titre}</b>${row.past ? "" : html`<span class="sr-only">${fadeLabel(c.clarte)}</span>`}</a>`.__raw
        : html`<span class="plaque panel none" data-aile="${LANES[i]}">${wingTag(LANES[i])}<b>—</b></span>`.__raw).join("");
    }
    const jump = (d) => {
      const i = Math.max(0, Math.min(rows.length - 1, rows.indexOf(current) + d));
      const t = rows.length > 1 ? i / (rows.length - 1) : 0;
      window.scrollTo({ top: t * maxScroll(), behavior: reducedMotion() ? "auto" : "smooth" });
    };
    const onKey = (e) => {
      if (e.target.closest("input, textarea")) return;
      if (e.key === "ArrowDown" || e.key === "PageDown") { e.preventDefault(); jump(1); }
      if (e.key === "ArrowUp" || e.key === "PageUp") { e.preventDefault(); jump(-1); }
    };
    el.querySelectorAll("[data-step]").forEach((b) => b.addEventListener("click", () => jump(Number(b.dataset.step))));
    addEventListener("scroll", update, { passive: true });
    addEventListener("resize", update);
    addEventListener("keydown", onKey);
    off.push(() => { removeEventListener("scroll", update); removeEventListener("resize", update); removeEventListener("keydown", onKey); document.body.style.removeProperty("--avance"); });
    update();
  }

  function bindTools() {
    el.querySelectorAll("[data-view]").forEach((b) => b.addEventListener("click", () => {
      if (b.disabled || b.dataset.view === view) return;
      view = b.dataset.view;
      try { localStorage.setItem(PREF, view); } catch { /* rien */ }
      window.scrollTo(0, 0);
      draw();
      el.querySelector(`[data-view="${view}"]`)?.focus();
      announce(view === "3d" ? L("Couloir 3D affiché.", "3D corridor shown.") : L("Vue liste affichée.", "List view shown."));
    }));
  }

  draw();
  return {
    title: L("Le musée", "The museum"),
    cleanup() { off.forEach((f) => f()); off = []; scene.when((s) => s.disposeCorridor?.()); }
  };
}
