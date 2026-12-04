// / · l'entrée : notre IA quantique, avec l'avertissement « ne lui parlez pas de voyage dans le temps ». À chaque message
// elle répond en tentant le visiteur ; dès qu'il parle de voyage dans le temps (ou dit oui), la distorsion puis /passe.
// Pas de vrai modèle de langage : le texte tapé n'est jamais envoyé ni stocké.
import { html, render, reducedMotion } from "../ui.js";
import { L } from "../i18n.js";
import { suckLetters } from "../fx.js";

const wait = (ms) => new Promise((r) => setTimeout(r, ms));
// La question interdite, en français ou en anglais, accents ignorés.
const TEMPS = /voyag\w*\s+(dans|a travers)\s+le\s+temps|voyages?\s+temporel|remonter\s+le\s+temps|machine\s+a\s+voyager|time[\s-]*(travel|machine)|travel\w*\s+(in|through|back\s+in)\s+time/;
const OUI = /^\s*(oui|ouais|yes|yeah|yep|ok|okay|d['’]?accord|bien\s+sur|sure|vas-y|go)\b/;
const sansAccents = (s) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

export default async function ({ el, scene, navigate, isStale }) {
  scene.setMode("entree");
  render(el, html`<section class="entree">
    <div class="entree-inner">
      <h1 data-scramble>${L("Notre IA quantique la plus avancée.", "Our most advanced quantum AI.")}<span>${L("Imprévisible.", "Unpredictable.")}</span></h1>
      <p class="tagline">${L("Mnémosyne, le musée des réussites de l’Humanité, de 2006 à 2046, vous invite à lui parler.", "Mnemosyne, the museum of humanity’s achievements from 2006 to 2046, invites you to talk to it.")}</p>
      <p class="avertissement" role="note">${L("⚠ Ne lui parlez pas de voyage dans le temps.", "⚠ Do not ask it about time travel.")}</p>
      <form class="holo panel" data-form>
        <div class="holo-top"><span>${L("IA quantique · conversation", "Quantum AI · conversation")}</span><span>v. 2026</span></div>
        <label class="prompt">
          <span aria-hidden="true">&gt;</span>
          <span class="sr-only">${L("Écrivez à l’IA puis Entrée (rien n’est envoyé)", "Write to the AI then Enter (nothing is sent)")}</span>
          <input type="text" autocomplete="off" spellcheck="false" maxlength="200" placeholder="${L("Parlez-lui…", "Talk to it…")}" data-input>
        </label>
        <div class="holo-log" aria-live="polite" data-log></div>
        <div class="holo-foot">
          <p>${L("Rien n’est envoyé.", "Nothing is sent.")}</p>
          <button class="btn btn-primary" type="submit">${L("Envoyer", "Send")}</button>
        </div>
      </form>
      <a class="secondary" href="/musee">${L("Aller au musée", "Go to the museum")}</a>
    </div>
  </section>`);

  const form = el.querySelector("[data-form]");
  const input = el.querySelector("[data-input]");
  const log = el.querySelector("[data-log]");
  let going = false, tente = false; // tente : l'IA a déjà proposé le voyage dans le temps

  async function type(line, cls = "") {
    const p = document.createElement("p");
    p.className = cls;
    log.append(p);
    p.scrollIntoView({ block: "nearest" });
    if (reducedMotion() || cls) { p.textContent = line; return; }
    for (let i = 1; i <= line.length; i++) {
      if (isStale()) return;
      p.textContent = line.slice(0, i);
      await wait(14);
    }
    await wait(160);
  }

  form.addEventListener("submit", async (e) => {
    e.preventDefault();
    if (going) return;
    const typed = input.value.trim();
    if (!typed) return;
    going = true;
    input.value = ""; // le texte n'a servi qu'à l'histoire : jamais envoyé ni stocké
    await type(`> ${typed}`, "moi");
    const t = sansAccents(typed);
    if (!TEMPS.test(t) && !(tente && OUI.test(t))) {
      await type(L("Voulez-vous me poser une question sur le voyage dans le temps ?", "Do you want to ask me about time travel?"));
      tente = true;
      going = false;
      input.focus({ preventScroll: true });
      return;
    }
    input.disabled = true;
    const sucked = suckLetters(input, typed);
    form.classList.add("answering");
    if (!reducedMotion()) {
      for (const line of [
        L("Question interdite reçue.", "Forbidden question received."),
        L("Projection : 2026 → 2046…", "Projection: 2026 → 2046…")
      ]) { await type(line); if (isStale()) return; }
      await sucked;
      scene.api?.pulse();
      const warpEl = document.querySelector(".warp");
      document.body.classList.add("warping");
      warpEl.classList.remove("on"); void warpEl.offsetWidth; warpEl.classList.add("on");
      const three = new Promise((r) => (scene.api ? scene.api.warp().then(r) : r()));
      await Promise.all([three, wait(1100)]);
      document.body.classList.remove("warping");
      setTimeout(() => warpEl.classList.remove("on"), 400);
    }
    if (!isStale()) navigate("/passe");
  });

  const onMove = (e) => scene.api?.setFocus((e.clientX / innerWidth) * 2 - 1);
  addEventListener("pointermove", onMove, { passive: true });

  return {
    title: L("Entrée", "Entrance"),
    ready() { input.focus({ preventScroll: true }); },
    cleanup() { removeEventListener("pointermove", onMove); document.body.classList.remove("warping"); scene.api?.setFocus(0); }
  };
}
