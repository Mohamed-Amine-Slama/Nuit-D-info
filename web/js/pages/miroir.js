// /miroir · la dernière porte : « Découvrez la plus grande réussite de 2046 ». Derrière, pas une machine : un miroir.
// Ce sont des humains qui ont inventé ces technologies, surmonté les catastrophes et reconstruit le monde.
import { api, votes } from "../api.js";
import { html, render, reducedMotion, announce } from "../ui.js";
import { L } from "../i18n.js";

const wait = (ms) => new Promise((r) => setTimeout(r, ms));

export default async function ({ el, scene, isStale }) {
  scene.setMode("futur", { annee: 2046 });
  const f = await api.futur().catch(() => null);
  const mine = votes.all();
  // Les choix du visiteur, reflétés dans la glace.
  const reflets = (f?.etapes || []).flatMap((s) => {
    const o = s.options.find((x) => x.lettre === mine[s.annee]);
    return o ? [`${s.annee} · ${o.titre}`] : [];
  });
  // Arrivé par la porte du bilan ou du musée (?entrer) : ce clic l'a déjà poussée, elle s'ouvre seule.
  const auto = new URLSearchParams(location.search).has("entrer");
  if (auto) history.replaceState(history.state, "", "/miroir");

  render(el, html`<section class="page miroir-page">
    <div class="seuil" data-seuil>
      <figure class="miroir" inert aria-hidden="true" data-miroir>
        <div class="glace">
          <h2 class="vous" tabindex="-1" data-vous>${L("Vous.", "You.")}</h2>
          ${reflets.length
            ? html`<ul class="reflets" aria-label="${L("Vos choix, reflétés", "Your choices, reflected")}">${reflets.map((r, i) => html`<li style="--i:${i}">${r}</li>`)}</ul>`
            : html`<p class="reflets-vide">${L("Votre reflet attend vos choix.", "Your reflection is waiting for your choices.")}</p>`}
        </div>
      </figure>
      <div class="porte porte-salle" data-porte>
        <p class="porte-kicker">${L("Salle 2046 · Dernière porte", "Room 2046 · Last door")}</p>
        <h1 class="porte-inscription">${L("Découvrez la plus grande réussite de 2046.", "Discover the greatest achievement of 2046.")}</h1>
        <button class="btn btn-primary" type="button" data-entrer>${L("Entrer", "Enter")}</button>
        <span class="poignee" aria-hidden="true"></span>
      </div>
    </div>
    <div class="miroir-suite" hidden data-suite>
      <aside class="cartel holo-card" style="--r:-1.2deg">
        <div class="card-top"><span class="porte-kicker">${L("2046 · Salle finale", "2046 · Final room")}</span><span class="card-letter">Inv. 2046-${L("Vous", "You")}</span></div>
        <h3>${L("L’être humain", "The human being")}</h3>
        <p>${L("Inventeur de chaque technologie de ce musée. Il a traversé les sécheresses, les épidémies et les crises, puis reconstruit le monde par son intelligence et sa solidarité.",
          "Inventor of every technology in this museum. Humans came through droughts, epidemics and crises, then rebuilt the world with their intelligence and solidarity.")}</p>
        <p class="muted">${L("Matériaux : curiosité, courage, entraide. Œuvre en cours.", "Materials: curiosity, courage, mutual aid. Work in progress.")}</p>
      </aside>
      <div class="message">
        <h2>${L("Pourquoi un miroir ?", "Why a mirror?")}</h2>
        <p class="lede">${L("Parce que ce sont des humains qui ont inventé ces technologies, surmonté les catastrophes et reconstruit le monde, grâce à leur intelligence et à leur solidarité.",
          "Because humans invented these technologies, overcame the catastrophes and rebuilt the world, through their intelligence and their solidarity.")}</p>
        <p class="maintenant">${L("Nous sommes en 2026. Le temps presse.", "It is 2026. Time is running out.")}</p>
        <p class="lede">${L("Ce futur ne se construira pas sans vous. Vous pouvez commencer dès aujourd’hui.", "This future will not be built without you. You can start today.")}</p>
        <p class="devise">${L("La technologie est un outil. Le véritable acteur du changement, c’est vous.", "Technology is a tool. The real agent of change is you.")}</p>
        <div class="btn-row">
          ${reflets.length
            ? html`<a class="btn btn-primary" href="/futur/bilan">${L("Vos premiers pas, dès 2026", "Your first steps, from 2026")}</a>`
            : html`<a class="btn btn-primary" href="/futur">${L("Commencer la visite guidée", "Start the guided tour")}</a>`}
          <a class="btn btn-ghost" href="/musee">${L("Revoir le musée", "Back to the museum")}</a>
        </div>
      </div>
    </div>
  </section>`);

  const seuil = el.querySelector("[data-seuil]");
  const miroir = el.querySelector("[data-miroir]");
  const entrer = el.querySelector("[data-entrer]");
  let ouvert = false;

  async function ouvrir() {
    if (ouvert) return;
    ouvert = true;
    entrer.disabled = true;
    seuil.classList.add("ouvre");
    if (!reducedMotion()) await wait(1300);
    if (isStale()) return;
    entrer.hidden = true;
    miroir.inert = false;
    miroir.removeAttribute("aria-hidden");
    seuil.classList.add("ouvert");
    el.querySelector("[data-suite]").hidden = false;
    el.querySelector("[data-vous]").focus({ preventScroll: true });
    announce(L("Derrière la porte, un miroir. La plus grande réussite de 2046, c’est vous.", "Behind the door, a mirror. The greatest achievement of 2046 is you."));
  }
  entrer.addEventListener("click", ouvrir);

  return {
    title: L("La dernière porte", "The last door"),
    ready() { if (auto) setTimeout(ouvrir, reducedMotion() ? 0 : 500); }
  };
}
