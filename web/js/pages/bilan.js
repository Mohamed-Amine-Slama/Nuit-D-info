// /futur/bilan · MON FUTUR (localStorage) face à NOTRE FUTUR (option en tête à chaque étape).
import { api, votes } from "../api.js";
import { html, render, wingTag, pct, fadeLabel, leaderOf, cheminBlock, porte, WINGS } from "../ui.js";
import { L } from "../i18n.js";

export default async function ({ el, scene, refreshMemory }) {
  scene.setMode("futur", { annee: 2046 });
  const f = await api.futur();
  refreshMemory();
  const mine = votes.all();
  const nVoted = f.etapes.filter((s) => mine[s.annee]).length;
  const same = f.etapes.filter((s) => mine[s.annee] && mine[s.annee] === leaderOf(s).lettre).length;
  const next = f.etapes.find((s) => !mine[s.annee]);

  const choices = (s, lettre) => html`<div class="bilan-choices" aria-hidden="true">
    ${s.options.map((o) => html`<span data-aile="${o.aile}" class="${o.lettre === lettre ? "on" : ""}">${WINGS[o.aile].label}</span>`)}
  </div>`;

  const mineCard = (s) => {
    const l = mine[s.annee];
    const o = l && s.options.find((x) => x.lettre === l);
    if (!o) return html`<div class="bilan-card panel" style="opacity:.7"><p class="kicker">${s.annee}</p><h3>${L("Pas encore choisi.", "Not chosen yet.")}</h3>
      <a class="btn btn-ghost" href="/futur/${s.annee}">${L("Choisir en", "Choose in")} ${s.annee}</a></div>`;
    return html`<a class="bilan-card panel c-card" data-aile="${o.aile}" href="/expo/${o.id}" style="--clarte:${o.clarte}">
      ${wingTag(o.aile)}<h3>${o.titre}</h3>
      <p class="results-meta">${pct(o.part)} % ${L("des votes", "of votes")} · ${L("netteté", "clarity")} ${pct(o.clarte)} %</p>
      <span class="sr-only">${fadeLabel(o.clarte)}</span>
      ${choices(s, l)}</a>`;
  };
  const oursCard = (s) => {
    const o = leaderOf(s);
    return html`<div class="bilan-card panel" data-aile="${o.aile}">
      ${wingTag(o.aile)}<h3><a href="/expo/${o.id}" style="color:inherit">${o.titre}</a></h3>
      <p class="results-meta">${L("En tête avec", "Leading with")} ${pct(o.part)} % ${L("des votes", "of votes")}</p>
      ${choices(s, o.lettre)}
      <details><summary>${L("Le chemin, dès 2026", "The path, starting 2026")}</summary>${cheminBlock(o.chemin, L("LE CHEMIN", "THE PATH"))}</details>
    </div>`;
  };

  render(el, html`<section class="page">
    <div class="page-head">
      <h1 data-scramble>${nVoted === f.etapes.length ? L("Voici le futur que vous avez gardé net.", "Here is the future you kept clear.") : L("Votre futur est encore en train de s’écrire.", "Your future is still being written.")}</h1>
      <p class="lede">${L("Vos choix à gauche, ceux de tous à droite.", "Your choices on the left, everyone’s on the right.")}</p>
    </div>
    <div class="btn-row" style="margin-bottom:34px;gap:34px">
      <p class="bilan-score">${same}/${nVoted || 0}<small>${L("comme la majorité", "same as the majority")}</small></p>
      <p class="bilan-score"><span data-count="${pct(f.memoire_collective)}">${pct(f.memoire_collective)} %</span><small>${L("de mémoire nette", "of memory still clear")}</small></p>
    </div>
    <div class="bilan-cols">
      <p class="bilan-colhead mine">${L("MON FUTUR", "MY FUTURE")}</p><span aria-hidden="true"></span><p class="bilan-colhead ours">${L("NOTRE FUTUR", "OUR FUTURE")}</p>
      ${f.etapes.map((s) => {
        const ok = mine[s.annee] && mine[s.annee] === leaderOf(s).lettre;
        return html`<div class="bilan-row" role="group" aria-label="${s.annee}${ok ? L(" : vous êtes d’accord avec le plus grand nombre", ": you agree with the majority") : ""}">
          ${mineCard(s)}
          <div class="bilan-node ${ok ? "same" : ""}"><span>${s.annee}</span></div>
          ${oursCard(s)}
        </div>`;
      })}
    </div>
    ${next ? "" : porte()}
    <div class="bilan-end panel">
      <p>${next ? L("Il reste des souvenirs à sauver.", "There are still memories to save.") : L("Partagez le musée.", "Share the museum.")}</p>
      <div class="btn-row">
        ${next ? html`<a class="btn btn-primary" href="/futur/${next.annee}">${L("Continuer en", "Continue in")} ${next.annee}</a>` : html`<a class="btn btn-primary" href="/musee">${L("Parcourir le musée", "Explore the museum")}</a>`}
        <a class="btn btn-ghost" href="/futur">${L("Toutes les étapes", "All steps")}</a>
      </div>
    </div>
  </section>`);
  return { title: L("Mon 2046", "My 2046") };
}
