// Effets visuels, tous décoratifs et coupés en mouvement réduit :
//   projecteur qui suit le curseur + inclinaison 3D des cartes · titres qui « se décodent » (░▒▓█ → lettres)
//   apparition au défilement · compteurs animés · boutons magnétiques · halo du curseur.
// Jamais appliqué au texte effacé : texte_efface reste exactement celui du serveur.
import { reducedMotion } from "./ui.js";

const SPOT = ".holo-card, .c-card, .milestone, .plaque, .bilan-card, .expo-main, .clarity, .holo, .expo-card";
const TILT = ".holo-card, .c-card, .milestone, .plaque, .bilan-card";
const MAGNET = "[data-magnet]"; // désactivé dans la direction « archive »
const REVEAL = ".c-row, .milestone, .bilan-card, .bilan-node, .passe-list > li, .holo-card, .chemin li, .c-portal, .memory-big, .expo-main, .expo-side > *";
const GLYPHS = "░▒▓█ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

let io = null;

export function initFx(main) {
  const fine = matchMedia("(pointer: fine)").matches;
  const aura = document.querySelector(".aura");
  let tilted = null, magnet = null, raf = 0, last = null;

  const frame = () => {
    raf = 0;
    const e = last;
    if (!e || reducedMotion()) return;
    aura?.style.setProperty("translate", `${e.clientX}px ${e.clientY}px`);
    const t = e.target instanceof Element ? e.target : null;

    const spot = t?.closest(SPOT);
    if (spot) {
      const r = spot.getBoundingClientRect();
      spot.style.setProperty("--mx", `${((e.clientX - r.left) / r.width) * 100}%`);
      spot.style.setProperty("--my", `${((e.clientY - r.top) / r.height) * 100}%`);
    }

    const card = fine ? t?.closest(TILT) : null;
    if (tilted && tilted !== card) { tilted.style.removeProperty("--tilt"); tilted.classList.remove("tilting"); }
    if (card) {
      const r = card.getBoundingClientRect();
      const dx = (e.clientX - r.left) / r.width - 0.5, dy = (e.clientY - r.top) / r.height - 0.5;
      const mag = Math.min(1, Math.hypot(dx, dy) * 2) * 7;
      card.style.setProperty("--tilt", `${(-dy).toFixed(3)} ${dx.toFixed(3)} 0 ${mag.toFixed(2)}deg`);
      card.classList.add("tilting");
    }
    tilted = card;

    const btn = fine ? t?.closest(MAGNET) : null;
    if (magnet && magnet !== btn) magnet.style.removeProperty("translate");
    if (btn && !btn.disabled) {
      const r = btn.getBoundingClientRect();
      btn.style.setProperty("translate", `${((e.clientX - r.left) / r.width - 0.5) * 10}px ${((e.clientY - r.top) / r.height - 0.5) * 8}px`);
    }
    magnet = btn;
  };
  document.addEventListener("pointermove", (e) => { last = e; if (!raf) raf = requestAnimationFrame(frame); }, { passive: true });
  document.addEventListener("pointerleave", () => aura?.style.setProperty("opacity", "0"));
  document.addEventListener("pointerenter", () => aura?.style.removeProperty("opacity"));

  io = "IntersectionObserver" in window
    ? new IntersectionObserver((entries) => entries.forEach((en) => {
        if (!en.isIntersecting) return;
        const t = en.target;
        io.unobserve(t);
        t.classList.add("rv-in", "seen");
        const done = (ev) => { if (ev.target !== t || ev.animationName !== "rise") return; t.classList.remove("rv", "rv-in"); t.removeEventListener("animationend", done); };
        t.addEventListener("animationend", done);
      }), { rootMargin: "0px 0px -8% 0px" })
    : null;


  // Chaque nouveau contenu de <main> (changement de page, re-rendu) est enrichi.
  new MutationObserver((muts) => {
    for (const m of muts) m.addedNodes.forEach((n) => n.nodeType === 1 && enhance(n));
  }).observe(main, { childList: true, subtree: true });
}

export function enhance(root) {
  if (reducedMotion()) return;
  const all = (sel) => [...(root.matches?.(sel) ? [root] : []), ...root.querySelectorAll(sel)];
  // (le décodage de titres en glyphes est retiré : trop « effet IA » pour l'archive)
  all("[data-count]").forEach(countUp);
  // Compteurs à rouleaux : on part de la valeur affichée, puis on roule jusqu'à la cible.
  const strips = all(".odo-s[data-n]");
  if (strips.length) requestAnimationFrame(() => requestAnimationFrame(() => strips.forEach((s) => { s.style.setProperty("--n", s.dataset.n); delete s.dataset.n; })));
  if (io) {
    let i = 0;
    all(REVEAL).forEach((el) => {
      if (el.classList.contains("rv") || el.closest(".rv:not(.rv-in)") && el !== root) return;
      el.classList.add("rv");
      el.style.setProperty("--i", String(i++ % 8));
      io.observe(el);
    });
  }
}

/** Le titre se « décode » : chaque lettre passe par des glyphes avant de se fixer. */
export function scramble(el) {
  if (el.dataset.scrambled) return;
  el.dataset.scrambled = "1";
  const nodes = [];
  const walk = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) if (walk.currentNode.nodeValue.trim() && !walk.currentNode.parentElement.closest(".sr-only")) nodes.push(walk.currentNode);
  if (!nodes.length) return;
  const finals = nodes.map((n) => n.nodeValue);
  if (!el.hasAttribute("aria-label")) { el.setAttribute("aria-label", el.textContent.replace(/\s+/g, " ").trim()); el.dataset.scrambleLabel = "1"; }
  const total = finals.reduce((a, s) => a + s.length, 0);
  const dur = Math.min(1300, 450 + total * 18);
  const t0 = performance.now();
  const tick = (now) => {
    const p = Math.min(1, (now - t0) / dur);
    let k = 0;
    nodes.forEach((n, j) => {
      const f = finals[j];
      let out = "";
      for (let c = 0; c < f.length; c++, k++) {
        const ch = f[c];
        const at = k / total;
        out += ch === " " || p >= at * 0.75 + 0.25 ? ch : GLYPHS[(Math.random() * GLYPHS.length) | 0];
      }
      n.nodeValue = out;
    });
    if (p < 1 && el.isConnected) requestAnimationFrame(tick);
    else {
      nodes.forEach((n, j) => (n.nodeValue = finals[j]));
      if (el.dataset.scrambleLabel) el.removeAttribute("aria-label");
    }
  };
  requestAnimationFrame(tick);
}

/** Les pourcentages montent de 0 à leur valeur. */
function countUp(el) {
  const to = Number(el.dataset.count);
  if (!Number.isFinite(to) || el.dataset.counted) return;
  el.dataset.counted = "1";
  const suffix = el.textContent.replace(/^\d+/, "");
  const t0 = performance.now(), dur = 900;
  const tick = (now) => {
    const p = Math.min(1, (now - t0) / dur);
    el.textContent = `${Math.round(to * (1 - Math.pow(1 - p, 3)))}${suffix}`;
    if (p < 1) requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
}

/** Traînée du curseur : des glyphes qui s'effacent █ → ▓ → ▒ → ░, comme les souvenirs. */
function glyphTrail() {
  const c = document.createElement("canvas");
  c.className = "trail";
  c.setAttribute("aria-hidden", "true");
  document.body.append(c);
  const g = c.getContext("2d");
  const dpr = Math.min(2, devicePixelRatio || 1);
  const size = () => { c.width = innerWidth * dpr; c.height = innerHeight * dpr; };
  size(); addEventListener("resize", size);
  const parts = [];
  const STEPS = ["█", "▓", "▒", "░"];
  let lx = null, ly = 0, acc = 0, raf = 0;
  const loop = (now) => {
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.clearRect(0, 0, c.width, c.height);
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    g.font = "12px 'JetBrains Mono', monospace";
    g.textAlign = "center"; g.textBaseline = "middle";
    const warm = /passe|musee/.test(document.body.dataset.era || "");
    for (let i = parts.length - 1; i >= 0; i--) {
      const p = parts[i];
      const t = Math.max(0, (now - p.t0) / p.life);
      if (t >= 1) { parts.splice(i, 1); continue; }
      p.x += p.vx; p.y += p.vy;
      g.globalAlpha = (1 - t) * 0.75;
      g.fillStyle = warm ? "#F2C98A" : "#7FEFFF";
      g.shadowColor = g.fillStyle; g.shadowBlur = 8 * (1 - t);
      g.fillText(STEPS[Math.min(3, Math.floor(t * 4))], p.x, p.y);
    }
    raf = parts.length ? requestAnimationFrame(loop) : 0;
  };
  document.addEventListener("pointermove", (e) => {
    if (reducedMotion() || e.pointerType !== "mouse") return;
    if (lx === null) { lx = e.clientX; ly = e.clientY; return; }
    acc += Math.hypot(e.clientX - lx, e.clientY - ly);
    lx = e.clientX; ly = e.clientY;
    if (acc < 16) return;
    acc = 0;
    if (parts.length > 70) parts.shift();
    parts.push({ x: lx, y: ly, vx: (Math.random() - 0.5) * 0.4, vy: -0.25 - Math.random() * 0.35, t0: performance.now(), life: 900 + Math.random() * 500 });
    if (!raf) raf = requestAnimationFrame(loop);
  }, { passive: true });
}

/** Les lettres tapées à l'entrée sont aspirées par l'orbe (purement visuel : rien n'est envoyé). */
export function suckLetters(input, text) {
  if (reducedMotion() || !text) return Promise.resolve();
  const r = input.getBoundingClientRect();
  const cs = getComputedStyle(input);
  const m = document.createElement("canvas").getContext("2d");
  m.font = `${cs.fontWeight} ${cs.fontSize} ${cs.fontFamily}`;
  const mark = document.querySelector(".brand-mark")?.getBoundingClientRect();
  // Logo caché sur la page de l'IA (largeur 0) : les lettres montent vers le haut de l'écran.
  const cx = mark?.width ? mark.left + mark.width / 2 : innerWidth / 2, cy = mark?.width ? mark.top + mark.height / 2 : 40;
  const chars = Array.from(text).slice(0, 48);
  let x = r.left + parseFloat(cs.paddingLeft) - input.scrollLeft;
  const anims = chars.map((ch, i) => {
    const w = m.measureText(ch).width;
    const s = document.createElement("span");
    s.className = "sucked";
    s.textContent = ch;
    s.style.cssText = `left:${x}px;top:${r.top + r.height / 2}px;font:${m.font}`;
    x += w;
    document.body.append(s);
    const dx = cx - parseFloat(s.style.left), dy = cy - (r.top + r.height / 2);
    const rot = (Math.random() - 0.5) * 540;
    const a = s.animate([
      { transform: "translate(0,-50%)", opacity: 1, filter: "blur(0)" },
      { transform: `translate(${dx * 0.25}px, calc(-50% + ${-40 - Math.random() * 60}px)) rotate(${rot / 3}deg) scale(1.4)`, opacity: 1, offset: 0.35 },
      { transform: `translate(${dx}px, calc(-50% + ${dy}px)) rotate(${rot}deg) scale(0)`, opacity: 0, filter: "blur(4px)" }
    ], { duration: 900 + Math.random() * 300, delay: i * 28, easing: "cubic-bezier(.6,0,.35,1)", fill: "forwards" });
    return a.finished.then(() => s.remove(), () => s.remove());
  });
  return Promise.all(anims);
}
