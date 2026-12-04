// / · l'entrée : le prompt clignotant de l'IA obscure. Le texte tapé n'est jamais envoyé ni stocké.
// Après Entrée, l'IA « répond » quelques lignes, puis la distorsion temporelle mène à /passe.
import { html, render, reducedMotion } from "../ui.js";
import { L } from "../i18n.js";
import { suckLetters } from "../fx.js";

const wait = (ms) => new Promise((r) => setTimeout(r, ms));

export default async function ({ el, scene, navigate, isStale }) {
  scene.setMode("entree");
  render(el, html`<section class="entree">
    <div class="entree-inner">
      <h1 data-scramble>${L("Nous avons vu 2046.", "We have seen 2046.")}<span>${L("Les souvenirs s’effacent déjà.", "The memories are already fading.")}</span></h1>
      <p class="tagline">${L("Un musée qui ne garde que ce que vous choisissez.", "A museum that only keeps what you choose.")}</p>
      <form class="holo panel" data-form>
        <div class="holo-top"><span>${L("Registre des visiteurs", "Visitors’ register")}</span><span>n° 2046</span></div>
        <label class="prompt">
          <span aria-hidden="true">&gt;</span>
          <span class="sr-only">${L("Écrivez un mot puis Entrée (rien n’est envoyé)", "Write a word then Enter (nothing is sent)")}</span>
          <input type="text" autocomplete="off" spellcheck="false" maxlength="200" placeholder="${L("Votre nom, un mot…", "Your name, a word…")}" data-input>
        </label>
        <div class="holo-log" aria-live="polite" data-log></div>
        <div class="holo-foot">
          <p>${L("Rien n’est envoyé.", "Nothing is sent.")}</p>
          <button class="btn btn-primary" type="submit">${L("Entrer", "Enter")}</button>
        </div>
      </form>
      <a class="secondary" href="/musee">${L("Aller au musée", "Go to the museum")}</a>
    </div>
  </section>`);

  const form = el.querySelector("[data-form]");
  const input = el.querySelector("[data-input]");
  const log = el.querySelector("[data-log]");
  let going = false;

  async function type(line) {
    const p = document.createElement("p");
    log.append(p);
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
    going = true;
    const typed = input.value;
    input.value = ""; // le texte n'a servi qu'à l'histoire : jamais envoyé ni stocké
    input.disabled = true;
    const sucked = suckLetters(input, typed);
    form.classList.add("answering");
    if (!reducedMotion()) {
      for (const line of [
        L("Inscrit au registre.", "Signed in the register."),
        L("Départ pour 2046…", "Leaving for 2046…")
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
