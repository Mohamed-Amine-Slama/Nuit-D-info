// /futur · l'antichambre : les quatre jalons et la mémoire collective.
import { api, votes } from "../api.js";
import { html, render, leaderOf, pct, registre, suivreRegistre, YEARS } from "../ui.js";
import { L } from "../i18n.js";

export default async function ({ el, scene, refreshMemory }) {
  scene.setMode("futur");
  const f = await api.futur();
  refreshMemory();
  const mine = votes.all();
  const next = YEARS.find((y) => !mine[y]);
  const m = f.memoire_collective;

  render(el, html`<section class="page">
    <div class="page-head" style="--mem:${m}">
      <p class="kicker">${L("Visite guidée · Exposition éphémère · 2031 → 2046", "Guided tour · Temporary exhibition · 2031 → 2046")}</p>
      <h1 data-scramble>${L("Quatre souvenirs à sauver.", "Four memories to save.")}</h1>
      <p class="lede">${L("Un vote par année. Le plus choisi reste lisible.", "One vote per year. The most chosen stays readable.")}</p>
    </div>
    <div class="memory-big" style="--mem:${m};margin-bottom:34px">
      <svg viewBox="0 0 40 40" aria-hidden="true"><circle class="track" cx="20" cy="20" r="16"></circle><circle class="value" cx="20" cy="20" r="16" pathLength="100"></circle></svg>
      <p><b data-count="${pct(m)}">${pct(m)} %</b><span class="muted">${L("de mémoire encore nette", "of memory still clear")}</span></p>
    </div>
    <ol class="milestones" aria-label="${L("Les quatre étapes", "The four steps")}">
      ${f.etapes.map((s) => {
        const done = mine[s.annee];
        const lead = leaderOf(s);
        return html`<li style="list-style:none"><a class="milestone panel ${done ? "is-done" : ""}" href="/futur/${s.annee}">
          <span class="y">${s.annee}</span>
          <span class="s ${done ? "done" : ""}">${done ? L("Votre choix est fait", "Your choice is made") : L("À écrire", "To write")}</span>
          <span class="t"><span class="muted">${L("En tête :", "Leading:")}</span> ${lead.titre}</span>
        </a></li>`;
      })}
    </ol>
    ${registre()}
    <div class="btn-row">
      ${next
        ? html`<a class="btn btn-primary" href="/futur/${next}">${next === YEARS[0] ? L(`Commencer en ${next}`, `Start in ${next}`) : `${L("Reprendre en", "Resume in")} ${next}`}</a>`
        : html`<a class="btn btn-primary" href="/futur/bilan">${L("Voir mon 2046", "See my 2046")}</a>`}
      <a class="btn btn-ghost" href="/musee">${L("Parcourir le musée", "Explore the museum")}</a>
    </div>
  </section>`);
  const suivi = suivreRegistre(el, refreshMemory, f);
  return { title: L("Écrire le futur", "Write the future"), cleanup: suivi.stop };
}
