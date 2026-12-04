// /passe · la vidéo du projet en plein écran. Fin, comme dans le sujet : la pellicule saute, le noir,
// « Retour en 2026… », puis la visite guidée commence en 2031. Échap passe directement à la fin.
import { html, render, reducedMotion, announce, YEARS } from "../ui.js";
import { L } from "../i18n.js";

const VIDEO = "https://pub-0b8ba08cf2734622bf6403b322e68d97.r2.dev/mnemosyne-2046.mp4";
const wait = (ms) => new Promise((r) => setTimeout(r, ms));

export default function ({ el, scene, navigate, isStale }) {
  scene.setMode("passe");
  const retour = [
    L("Retour en 2026. Vos souvenirs du futur s’effacent déjà.", "Back in 2026. Your memories of the future are already fading."),
    L("Le temps presse : à vous de décider lesquels survivront.", "Time is running out: you decide which ones survive.")
  ];
  render(el, html`<section class="passe-video">
    <video src="${VIDEO}" controls playsinline preload="auto" aria-label="${L("Mnémosyne 2046, la vidéo", "Mnemosyne 2046, the video")}"></video>
    <div class="coupure">${retour.map((t) => html`<p>${t}</p>`)}</div>
  </section>`);
  const section = el.querySelector(".passe-video");
  const video = section.querySelector("video");

  let done = false;
  // La pellicule saute, le noir tombe, les deux phrases restent quelques secondes, puis 2031.
  async function finish() {
    if (done) return;
    done = true;
    video.pause();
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
  video.addEventListener("ended", finish);
  const onKey = (e) => { if (e.key === "Escape") finish(); };
  addEventListener("keydown", onKey);

  return {
    title: L("Le passé", "The past"),
    // Sans geste du visiteur (lien direct), le navigateur refuse le son : on lance alors la vidéo en muet.
    ready() { if (!reducedMotion()) video.play().catch(() => { video.muted = true; video.play().catch(() => {}); }); },
    cleanup() { removeEventListener("keydown", onKey); document.body.classList.remove("noir"); }
  };
}
