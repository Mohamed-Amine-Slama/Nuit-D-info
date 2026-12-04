// /expo/:id · une exposition : année, aile, titre, texte. Pour le futur : barre de vote,
// bouton de vote et « Le chemin » s'il est révélé. Sur le côté, un tirage photo avec son crédit.
import { api, votes, ApiError } from "../api.js";
import { html, render, wingTag, pct, fadeLabel, isFuture, cheminBlock, announce, votesLabel, effaceHTML, photo, credits } from "../ui.js";
import { L } from "../i18n.js";

export default async function ({ el, params, scene, refreshMemory, isStale }) {
  let e = await api.expo(params[0]);
  let prevText = null;
  const future = isFuture(e);
  scene.setMode(future ? "futur" : "passe", future ? { annee: e.annee } : {});

  function draw() {
    const mine = future ? votes.get(e.annee) : null;
    render(el, html`<section class="page">
      <nav class="crumbs" aria-label="${L("Fil d’Ariane", "Breadcrumb")}"><a href="/musee">${L("Le musée", "The museum")}</a><span aria-hidden="true">/</span>
        ${future ? html`<a href="/futur/${e.annee}">${e.annee}</a>` : html`<span>${e.annee}</span>`}</nav>
      <div class="expo">
        <article class="expo-main panel ${future ? "future" : "past"}" data-aile="${e.aile}" ${future ? { __raw: `style="--clarte:${Number(e.clarte)}"` } : ""}>
          <p class="expo-year">${e.annee}</p>
          ${wingTag(e.aile)}
          <h1 data-scramble>${e.titre}</h1>
          ${future
            ? html`<p class="efface">${effaceHTML(e.texte_efface, prevText)}</p><p class="sr-only">${fadeLabel(e.clarte)}</p>`
            : html`<p class="expo-text">${e.texte}</p>`}
          ${future ? cheminBlock(e.chemin) : ""}
        </article>
        <aside class="expo-side">
          <div class="plate">${photo(e, "plate-photo")}<p class="plate-cap" data-cap>${future ? L("Image d’illustration", "Illustration") : e.titre}</p></div>
          ${future ? html`<div class="clarity panel" data-aile="${e.aile}">
            <div class="clarity-row"><span>${L("Part des votes", "Share of votes")}</span><b data-count="${pct(e.part)}">${pct(e.part)} %</b></div>
            <div class="meter" role="img" aria-label="${pct(e.part)} % ${L("des votes", "of votes")}"><span style="--v:${e.part}"></span></div>
            <div class="clarity-row"><span>${L("Netteté", "Clarity")}</span><b data-count="${pct(e.clarte)}">${pct(e.clarte)} %</b></div>
            <div class="meter" aria-hidden="true"><span style="--v:${e.clarte}"></span></div>
            <p class="results-meta">${votesLabel(e.votes)}${mine === e.lettre ? L(" · dont le vôtre", " · including yours") : ""}</p>
            <p class="notice" role="alert" hidden data-error></p>
            ${mine
              ? html`<a class="btn btn-ghost" href="/futur/${e.annee}">${mine === e.lettre ? L("Voir l’étape", "See the step") : L("Vous avez choisi un autre futur", "You chose another future")}</a>`
              : html`<button class="btn btn-primary" type="button" data-vote>${L("Choisir ce futur", "Choose this future")}</button>`}
          </div>` : html`<a class="btn btn-gold" href="/passe">${L("Revoir le passé", "Replay the past")}</a>`}
        </aside>
      </div>
    </section>`);
    el.querySelector("[data-vote]")?.addEventListener("click", vote);
    credits().then((c) => {
      const cap = el.querySelector("[data-cap]"), x = c[e.id];
      if (!cap || !x) return;
      cap.append(" · ", Object.assign(document.createElement("a"), { href: x.source, rel: "noopener", textContent: `${x.auteur || L("source", "source")}, ${x.licence}` }));
    });
  }

  async function vote(ev) {
    const btn = ev.currentTarget; btn.disabled = true;
    try {
      const step = await api.voter(e.annee, e.lettre);
      if (isStale()) return;
      votes.set(e.annee, e.lettre);
      prevText = e.texte_efface;
      e = step.options.find((o) => o.id === e.id) || e;
      draw();
      announce(`${L("Vote enregistré", "Vote recorded")} : ${pct(e.part)} % ${L("des votes", "of votes")}. ${fadeLabel(e.clarte)}`);
      scene.api?.pulse();
      refreshMemory();
    } catch (err) {
      btn.disabled = false;
      const p = el.querySelector("[data-error]");
      const s = err instanceof ApiError ? err.status : 0;
      p.textContent = s === 429 ? L("Vous votez trop vite : attendez quelques secondes.", "You are voting too fast: wait a few seconds.") : s === 400 ? L("Ce choix n’est pas valide.", "This choice is not valid.") : L("Le vote n’a pas pu être envoyé. Réessayez.", "The vote could not be sent. Try again.");
      p.hidden = false;
    }
  }

  draw();
  return { title: e.titre };
}

