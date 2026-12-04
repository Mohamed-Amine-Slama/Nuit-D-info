// /futur/:annee · la chambre de décision : 3 souvenirs, 1 vote, puis les parts du vote.
import { api, votes, ApiError } from "../api.js";
import { html, raw, render, wingTag, pct, fadeLabel, leaderOf, isLead, cheminBlock, announce, reducedMotion, votesLabel, photo, effaceHTML, restoredCount, odometer, registre, suivreRegistre, YEARS } from "../ui.js";
import { L } from "../i18n.js";

export default async function ({ el, params, navigate, scene, refreshMemory, isStale }) {
  const annee = Number(params[0]);
  if (!YEARS.includes(annee)) throw Object.assign(new Error("404"), { status: 404 });
  scene.setMode("futur", { annee });

  let step = await api.etape(annee);
  let mine = votes.get(annee);
  let busy = false;
  let prevTexts = null; // texte_efface avant le vote, pour animer les lettres retrouvées / perdues
  // Le compteur à rouleaux part de la dernière année visitée (2026 au premier passage).
  let fromYear = 2026;
  try { fromYear = Number(sessionStorage.getItem("mnemosyne-last-year")) || 2026; sessionStorage.setItem("mnemosyne-last-year", annee); } catch { /* rien */ }
  const idx = YEARS.indexOf(annee);
  const next = YEARS[idx + 1];

  const stepsNav = () => {
    const all = votes.all();
    return html`<nav aria-label="${L("Étapes du futur", "Steps of the future")}"><ol class="steps">
      ${YEARS.map((y) => html`<li><a href="/futur/${y}" class="${all[y] ? "done" : ""}" ${raw(y === annee ? 'aria-current="step"' : "")}>${y}</a></li>`)}
      <li><a href="/futur/bilan" class="bilan">${L("Mon 2046", "My 2046")}</a></li>
    </ol></nav>`;
  };

  const card = (o) => {
    const voted = !!mine;
    const lead = isLead(o);
    return html`<article class="holo-card ${voted && o.lettre === mine ? "mine" : ""} ${voted && lead ? "lead" : ""}" data-aile="${o.aile}" data-lettre="${o.lettre}" style="--clarte:${o.clarte}" aria-labelledby="t-${o.id}">
      <div class="card-top">${wingTag(o.aile)}<span class="card-letter">${L("Inv.", "Inv.")} ${annee}-${o.lettre.toUpperCase()}</span></div>
      ${voted && o.lettre === mine ? html`<span class="stamp ${prevTexts ? "fresh" : ""}" aria-hidden="true">${L("Classé", "Filed")}</span>` : ""}
      ${photo(o, "card-photo")}
      <h2 id="t-${o.id}">${o.titre}</h2>
      <p class="efface" aria-describedby="f-${o.id}">${effaceHTML(o.texte_efface, prevTexts?.[o.id])}</p>
      <span class="sr-only" id="f-${o.id}">${fadeLabel(o.clarte)}</span>
      ${voted
        ? html`<div class="results">
            <div class="results-line"><span class="results-pct" data-count="${pct(o.part)}">${pct(o.part)} %</span>
              <span class="results-meta">${votesLabel(o.votes)}${o.lettre === mine ? L(" · votre choix", " · your choice") : ""}</span></div>
            ${prevTexts && o.lettre === mine ? html`<p class="restored">${(() => { const n = restoredCount(o.texte_efface, prevTexts[o.id]);
              return n ? L(`${n} lettre${n > 1 ? "s" : ""} retrouvée${n > 1 ? "s" : ""}`, `${n} letter${n > 1 ? "s" : ""} restored`) : L("Un vote de plus", "One more vote"); })()}</p>` : ""}
            <div class="meter" role="img" aria-label="${pct(o.part)} % ${L("des votes", "of votes")}"><span style="--v:${o.part}"></span></div>
            ${lead ? html`<span class="badge">${L("En tête · souvenir net", "Leading · clear memory")}</span>` : html`<span class="results-meta">${L("Netteté", "Clarity")} ${pct(o.clarte)} %</span>`}
          </div>
          ${cheminBlock(o.chemin, lead ? undefined : L("VOTRE CHEMIN · DÈS 2026", "YOUR PATH · STARTING 2026"))}`
        : html`<button class="btn btn-ghost vote-btn" type="button" data-vote="${o.lettre}">${L("Choisir ce futur", "Choose this future")}<span class="sr-only"> : ${o.titre}</span></button>`}
      <a class="results-meta" href="/expo/${o.id}">${L("Voir l’exposition", "View the exhibit")}</a>
    </article>`;
  };

  function draw(enter = false) {
    const lead = leaderOf(step);
    render(el, html`<section class="page">
      ${stepsNav()}
      <header class="chamber-head">
        <p class="kicker">${L("Visite guidée", "Guided tour")} · ${idx + 1} / ${YEARS.length}</p>
        <h1 class="big-year ${enter ? "enter" : ""}" data-text="${annee}"><span class="sr-only">${L("Année", "Year")} ${annee}</span>${odometer(annee, enter ? fromYear : annee)}</h1>
        <p class="lede">${mine
          ? L("Le plus choisi reste lisible. Les autres s’effacent.", "The most chosen stays readable. The others fade.")
          : L("Laquelle doit rester lisible ?", "Which one should stay readable?")}</p>
      </header>
      <p class="notice" role="alert" hidden data-error></p>
      <div class="cards">${step.options.map(card)}</div>
      ${registre()}
      <footer class="chamber-foot">
        <p>${mine
          ? html`${L("En", "In")} ${annee}, ${L("le futur le plus net est", "the clearest future is")} <strong>${lead.titre}</strong>.`
          : ""}</p>
        <div class="btn-row">
          ${mine
            ? next
              ? html`<a class="btn btn-primary" href="/futur/${next}" data-next>${L("Continuer vers", "Continue to")} ${next}</a>`
              : html`<a class="btn btn-primary" href="/futur/bilan" data-next>${L("Voir mon 2046", "See my 2046")}</a>`
            : html`<a class="btn btn-ghost" href="/futur">${L("Toutes les étapes", "All steps")}</a>`}
        </div>
      </footer>
    </section>`);
    el.querySelectorAll("[data-vote]").forEach((b) => b.addEventListener("click", () => vote(b.dataset.vote)));
  }

  function showError(msg) {
    const p = el.querySelector("[data-error]");
    p.textContent = msg; p.hidden = false;
    announce(msg);
  }

  async function vote(lettre) {
    if (busy || mine) return;
    busy = true;
    const cards = el.querySelector(".cards");
    const chosen = el.querySelector(`.holo-card[data-lettre="${lettre}"]`);
    el.querySelectorAll("[data-vote]").forEach((b) => (b.disabled = true));
    cards.classList.add("voting");
    chosen?.classList.add("is-selected");
    chosen?.insertAdjacentHTML("beforeend", `<span class="stamp fresh" aria-hidden="true">${L("Classé", "Filed")}</span>`);
    chosen?.classList.add("thud");
    scene.when((s) => s.pulse?.());
    try {
      const [updated] = await Promise.all([api.voter(annee, lettre), new Promise((r) => setTimeout(r, reducedMotion() ? 0 : 750))]);
      if (isStale()) return;
      prevTexts = Object.fromEntries(step.options.map((x) => [x.id, x.texte_efface]));
      step = updated;
      votes.set(annee, lettre);
      mine = lettre;
      draw();
      const o = step.options.find((x) => x.lettre === lettre);
      announce(L(`Vote enregistré pour « ${o.titre} » : ${pct(o.part)} % des votes. `, `Vote recorded for “${o.titre}”: ${pct(o.part)} % of votes. `) + fadeLabel(o.clarte));
      el.querySelector("[data-next]")?.focus({ preventScroll: true });
      suivi.maj();
    } catch (e) {
      if (isStale()) return;
      busy = false;
      cards.classList.remove("voting");
      chosen?.classList.remove("is-selected");
      chosen?.querySelectorAll(".stamp").forEach((x) => x.remove());
      chosen?.classList.remove("thud");
      el.querySelectorAll("[data-vote]").forEach((b) => (b.disabled = false));
      const s = e instanceof ApiError ? e.status : 0;
      if (s === 429) showError(L("Doucement : vous votez trop vite. Attendez quelques secondes puis réessayez.", "Easy: you are voting too fast. Wait a few seconds and try again."));
      else if (s === 400) showError(L("Ce choix n’est pas valide. Choisissez l’une des trois cartes.", "This choice is not valid. Pick one of the three cards."));
      else if (s === 404) navigate("/futur", { replace: true });
      else showError(L("Le vote n’a pas pu être envoyé. Vérifiez votre connexion et réessayez.", "The vote could not be sent. Check your connection and try again."));
    }
  }

  draw(true);
  const suivi = suivreRegistre(el, refreshMemory);
  return { title: `${annee} · ${L("Écrire le futur", "Write the future")}`, cleanup: suivi.stop };
}
