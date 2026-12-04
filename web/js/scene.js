// Mnémosyne 2046 · scène Three.js partagée par toutes les pages (fond décoratif, aria-hidden).
// createScene(canvas, { lowPower, reducedMotion }) →
//   { setMode, setMemory, setFocus, pulse, warp, buildCorridor, setProgress, disposeCorridor }
import * as THREE from "three";
import { L } from "./i18n.js";
import { fadeLabel } from "./ui.js";

const GOLD = new THREE.Color(0xd9ad72), CYAN = new THREE.Color(0xf1e6cf), BLUE = new THREE.Color(0x8a7a5e);
const WARM_FOG = new THREE.Color(0x1d150d), NIGHT_FOG = new THREE.Color(0x17110b);
// Le couloir est en papier, comme le reste du musée : les encres des ailes, pas des néons.
const WING_HEX = { innovation: 0x1f4e79, decouverte: 0x5b3f8c, aventure: 0x9a5518 };
const PAPER = new THREE.Color(0xefe7d6), PAPER_FUT = new THREE.Color(0xf8f3e8);
const LANE_X = { innovation: -3.4, decouverte: 0, aventure: 3.4 };
const ROW_GAP = 4.2;

export function createScene(canvas, { lowPower = false, reducedMotion = false } = {}) {
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: !lowPower, alpha: true, powerPreference: lowPower ? "low-power" : "high-performance" });
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, lowPower ? 1.25 : 2));
  renderer.setClearColor(0xefe7d6, 0); // transparent : le hall du musée (fond CSS) se voit derrière le couloir
  renderer.outputColorSpace = THREE.SRGBColorSpace;

  const scene = new THREE.Scene();
  scene.fog = new THREE.FogExp2(PAPER.clone(), 0.045);
  const camera = new THREE.PerspectiveCamera(60, 1, 0.1, 400);
  camera.position.set(0, 0, 9);

  // Pas de bloom : sur du papier, tout dépasserait le seuil et le couloir deviendrait un halo.

  // ------------------------------------------------------------ Poussière d'étoiles
  const N = lowPower ? 900 : 2200;
  const dustGeo = new THREE.BufferGeometry();
  const pos = new Float32Array(N * 3), seed = new Float32Array(N);
  for (let i = 0; i < N; i++) {
    pos[i * 3] = (Math.random() - 0.5) * 60;
    pos[i * 3 + 1] = (Math.random() - 0.5) * 36;
    pos[i * 3 + 2] = -Math.random() * 120 + 20;
    seed[i] = Math.random();
  }
  dustGeo.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  dustGeo.setAttribute("seed", new THREE.BufferAttribute(seed, 1));
  const dustMat = new THREE.PointsMaterial({ size: 0.05, color: 0x6b6255, transparent: true, opacity: 0.35, depthWrite: false, sizeAttenuation: true });
  const dust = new THREE.Points(dustGeo, dustMat);
  scene.add(dust);

  // ------------------------------------------------------------ Sphère temporelle + anneaux
  const orb = new THREE.Group();
  const shell = new THREE.Mesh(new THREE.IcosahedronGeometry(1.6, lowPower ? 2 : 3),
    new THREE.MeshBasicMaterial({ color: CYAN, wireframe: true, transparent: true, opacity: 0.22, depthWrite: false }));
  const core = new THREE.Mesh(new THREE.SphereGeometry(0.55, 32, 16), new THREE.MeshBasicMaterial({ color: 0xffe2b0 }));
  const halo = new THREE.Sprite(new THREE.SpriteMaterial({ map: glowTexture(), color: CYAN, transparent: true, opacity: 0.6, depthWrite: false, blending: THREE.AdditiveBlending }));
  halo.scale.set(6, 6, 1);
  orb.add(shell, core, halo);
  const rings = [];
  [[2.4, 0x45e5ff, 0.6], [3.1, 0xd9ad72, 0.45], [3.9, 0x387bff, 0.35]].forEach(([r, c, o], i) => {
    const ring = new THREE.Mesh(new THREE.TorusGeometry(r, 0.012 + i * 0.004, 8, 160),
      new THREE.MeshBasicMaterial({ color: c, transparent: true, opacity: o, depthWrite: false, blending: THREE.AdditiveBlending }));
    ring.rotation.set(Math.PI / 2 + (i - 1) * 0.35, i * 0.6, 0);
    ring.userData.speed = (i % 2 ? -1 : 1) * (0.12 + i * 0.05);
    rings.push(ring); orb.add(ring);
  });
  scene.add(orb);

  // ------------------------------------------------------------ Sol de la chambre (mode futur)
  const grid = new THREE.GridHelper(80, 60, 0x4a3d2c, 0x2a2117);
  grid.material.transparent = true; grid.material.opacity = 0.35; grid.material.depthWrite = false;
  grid.position.y = -3.2;
  scene.add(grid);

  // ------------------------------------------------------------ État
  let mode = "entree", memory = 0.5, focusX = 0, pulseT = 0, warpT = -1, warpResolve = null;
  let progress = 0, corridor = null, hovered = null, disposed = false;
  const target = { cam: new THREE.Vector3(0, 0, 9), look: new THREE.Vector3(0, 0, 0), orbPos: new THREE.Vector3(0, 0.2, 0), orbScale: 1, fog: PAPER.clone(), dust: new THREE.Color(0x6b6255), grid: 0 };
  const look = new THREE.Vector3();

  function setMode(m, opts = {}) {
    mode = m;
    orb.visible = m !== "musee";
    if (m !== "musee") disposeCorridor();
    switch (m) {
      case "entree":
        target.cam.set(0, 0, 9); target.look.set(0, 0, 0); target.orbPos.set(0, -2.2, -3); target.orbScale = 1;
        target.fog.copy(NIGHT_FOG); target.dust.set(0xe8dcc0); target.grid = 0; break;
      case "passe":
        target.cam.set(0, 0.5, 10); target.look.set(0, 0, 0); target.orbPos.set(0, 0, -14); target.orbScale = 1.6;
        target.fog.copy(WARM_FOG); target.dust.copy(GOLD); target.grid = 0; break;
      case "futur": {
        const y = opts.annee ? (opts.annee - 2031) / 15 : 0;
        target.cam.set(0, 1.2, 11); target.look.set(0, 0, -4); target.orbPos.set(0, 3.2 + y, -10); target.orbScale = 0.9 + y * 0.4;
        target.fog.copy(NIGHT_FOG); target.dust.set(0xe8dcc0); target.grid = 0.4; break;
      }
      case "musee":
        target.fog.copy(PAPER); target.dust.set(0x6b6255); target.grid = 0; break;
      default:
        target.cam.set(0, 0, 9); target.look.set(0, 0, 0); target.fog.copy(NIGHT_FOG); target.grid = 0;
    }
  }
  const setMemory = (m) => { memory = Math.max(0, Math.min(1, Number(m) || 0)); };
  const setFocus = (x) => { focusX = Math.max(-1, Math.min(1, Number(x) || 0)); };
  const pulse = () => { pulseT = 1; };
  function warp() {
    if (reducedMotion || !running) return Promise.resolve(); // canvas caché : rien à montrer, rien à attendre
    warpT = 0;
    return new Promise((r) => { warpResolve = r; });
  }

  // ------------------------------------------------------------ Couloir du musée
  // rows : [{ annee, past, cells: [item|null, item|null, item|null] }], de 2006 à 2046.
  // item : { id, aile, titre, clarte }
  function buildCorridor(rows, { onHover, onClick } = {}) {
    disposeCorridor();
    const group = new THREE.Group();
    const panels = [];
    const disposables = [];
    const portalIndex = rows.findIndex((r) => !r.past);
    const zOf = (i) => -i * ROW_GAP - (i >= portalIndex && portalIndex >= 0 ? ROW_GAP : 0);

    rows.forEach((row, i) => {
      const z = zOf(i);
      // Marqueur d'année au sol
      const yTex = textTexture(String(row.annee), { w: 256, h: 96, font: "700 64px IBM Plex Mono, monospace", color: row.past ? "#9A8F7C" : "#1C1A17" });
      const yMat = new THREE.MeshBasicMaterial({ map: yTex, transparent: true, depthWrite: false, opacity: row.cells.some(Boolean) ? 0.9 : 0.35 });
      const yMesh = new THREE.Mesh(new THREE.PlaneGeometry(1.8, 0.68), yMat);
      yMesh.rotation.x = -Math.PI / 2; yMesh.position.set(-6.4, -2.1, z);
      group.add(yMesh); disposables.push(yTex, yMat, yMesh.geometry);

      row.cells.forEach((item) => {
        if (!item) return;
        const clarte = row.past ? 1 : item.clarte;
        const tex = panelTexture(item, row.annee, row.past, clarte);
        const mat = new THREE.MeshBasicMaterial({ map: tex, transparent: true, opacity: row.past ? 1 : 0.3 + 0.7 * clarte, depthWrite: false, side: THREE.DoubleSide });
        const mesh = new THREE.Mesh(new THREE.PlaneGeometry(2.9, 1.8), mat);
        mesh.position.set(LANE_X[item.aile] ?? 0, 0, z);
        mesh.userData = { item, baseY: 0, phase: Math.random() * 6, past: row.past, op: mat.opacity };
        group.add(mesh); panels.push(mesh); disposables.push(tex, mat, mesh.geometry);
        const edge = new THREE.LineSegments(new THREE.EdgesGeometry(mesh.geometry), new THREE.LineBasicMaterial({ color: WING_HEX[item.aile], transparent: true, opacity: row.past ? 0.7 : 0.25 + 0.6 * clarte }));
        edge.userData.op = edge.material.opacity;
        mesh.add(edge); disposables.push(edge.geometry, edge.material);
      });
    });

    // Portail 2026 · « LE POINT DE BASCULE »
    if (portalIndex >= 0) {
      const z = zOf(portalIndex) + ROW_GAP;
      const portal = new THREE.Group();
      // 2026 : le trait rouge de la vue liste, en anneau.
      const torus = new THREE.Mesh(new THREE.TorusGeometry(4.6, 0.05, 12, 200), new THREE.MeshBasicMaterial({ color: 0xb3261e, transparent: true, opacity: 0.95, depthWrite: false }));
      const torus2 = new THREE.Mesh(new THREE.TorusGeometry(4.85, 0.015, 8, 200), new THREE.MeshBasicMaterial({ color: 0x1c1a17, transparent: true, opacity: 0.45, depthWrite: false }));
      const lTex = textTexture(L("2026 · LE POINT DE BASCULE", "2026 · THE TIPPING POINT"), { w: 1024, h: 96, font: "600 44px IBM Plex Mono, monospace", color: "#B3261E" });
      const lMat = new THREE.MeshBasicMaterial({ map: lTex, transparent: true, depthWrite: false });
      const label = new THREE.Mesh(new THREE.PlaneGeometry(6, 0.56), lMat);
      label.position.y = 5.4;
      portal.add(torus, torus2, label);
      portal.position.set(0, 0.6, z);
      portal.userData.spin = [torus, torus2];
      group.add(portal);
      disposables.push(torus.geometry, torus.material, torus2.geometry, torus2.material, lTex, lMat, label.geometry);
      corridor_portal = portal;
    }

    // Sol du couloir
    const floor = new THREE.GridHelper(14, 14, 0x9a8f7c, 0xcfc3aa);
    floor.scale.z = (rows.length * ROW_GAP + 20) / 14;
    floor.position.set(0, -2.2, zOf(rows.length - 1) / 2);
    floor.material.transparent = true; floor.material.opacity = 0.5; floor.material.depthWrite = false;
    floor.renderOrder = -1; // le sol d'abord : ses lignes ne passent plus devant les fiches
    group.add(floor); disposables.push(floor.geometry, floor.material);

    scene.add(group);
    const length = -zOf(rows.length - 1);
    corridor = { group, panels, disposables, length, onHover, onClick, portalZ: portalIndex >= 0 ? zOf(portalIndex) + ROW_GAP : 0, rows, zOf };
    progress = 0;
    window.addEventListener("pointermove", onPointerMove, { passive: true });
    window.addEventListener("click", onPointerClick);
    return { yearAt: (t) => yearAt(t) };
  }
  let corridor_portal = null;

  // Année la plus proche de la caméra pour une progression t (0..1)
  function yearAt(t) {
    if (!corridor) return null;
    const z = -t * corridor.length + 4; // panneau juste devant la caméra
    let best = 0, d = Infinity;
    corridor.rows.forEach((r, i) => { const dd = Math.abs(corridor.zOf(i) - z); if (dd < d) { d = dd; best = i; } });
    return corridor.rows[best];
  }

  function setProgress(t) { progress = Math.max(0, Math.min(1, Number(t) || 0)); }

  function disposeCorridor() {
    if (!corridor) return;
    window.removeEventListener("pointermove", onPointerMove);
    window.removeEventListener("click", onPointerClick);
    scene.remove(corridor.group);
    corridor.disposables.forEach((d) => d.dispose?.());
    corridor = null; corridor_portal = null; hovered = null;
  }

  const ray = new THREE.Raycaster(), ndc = new THREE.Vector2();
  function pick(e) {
    if (!corridor || !e.target?.closest?.(".stage-hit")) return null;
    ndc.set((e.clientX / innerWidth) * 2 - 1, -(e.clientY / innerHeight) * 2 + 1);
    ray.setFromCamera(ndc, camera);
    const hit = ray.intersectObjects(corridor.panels.filter((p) => p.visible), false)[0];
    return hit ? hit.object : null;
  }
  function onPointerMove(e) {
    if (!corridor) return;
    const obj = pick(e);
    if (obj !== hovered) {
      hovered = obj;
      corridor.onHover?.(obj ? obj.userData.item : null);
    }
    focusX = (e.clientX / innerWidth) * 2 - 1;
  }
  function onPointerClick(e) {
    const obj = pick(e);
    if (obj) corridor.onClick?.(obj.userData.item);
  }

  // ------------------------------------------------------------ Boucle
  function resize() {
    const w = innerWidth, h = innerHeight;
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    camera.fov = w < 700 ? 72 : 60;
    camera.updateProjectionMatrix();
  }
  window.addEventListener("resize", resize);
  resize();

  const clock = new THREE.Clock();
  let raf = 0, running = false, shown = false, t = 0;
  const lerp = (a, b, k) => a + (b - a) * k;
  const tmpColor = new THREE.Color();

  function frame() {
    if (!running || disposed) return;
    raf = requestAnimationFrame(frame);
    const dt = Math.min(clock.getDelta(), 0.05);
    const speed = reducedMotion ? 0 : 1;
    t += dt * speed;
    const k = 1 - Math.pow(0.02, dt);

    // Caméra
    if (mode === "musee" && corridor) {
      const z = -progress * corridor.length;
      target.cam.set(focusX * 0.6, 0.9, z + 7.5);
      target.look.set(focusX * 0.3, 0, z - 6);
      // Brouillard de papier : un peu plus clair après 2026, là où l'encre n'a pas encore séché.
      const after = z < corridor.portalZ ? 1 : Math.max(0, 1 - (z - corridor.portalZ) / (ROW_GAP * 2));
      target.fog.copy(PAPER).lerp(PAPER_FUT, after);
    } else if (mode !== "musee") {
      target.cam.x = focusX * 0.8;
    }
    camera.position.lerp(target.cam, reducedMotion ? 1 : k * 2);
    look.lerp(target.look, reducedMotion ? 1 : k * 2);
    camera.lookAt(look);

    scene.fog.color.lerp(target.fog, k);
    renderer.setClearColor(scene.fog.color, 0);
    dustMat.color.lerp(target.dust, k);
    grid.material.opacity = lerp(grid.material.opacity, target.grid, k);
    grid.visible = grid.material.opacity > 0.01;

    // Orbe
    orb.position.lerp(target.orbPos, k);
    const s = lerp(orb.scale.x, target.orbScale * (1 + pulseT * 0.25), k * 3);
    orb.scale.setScalar(s);
    shell.rotation.y += dt * 0.12 * speed; shell.rotation.x += dt * 0.05 * speed;
    rings.forEach((r) => { r.rotation.z += dt * r.userData.speed * (0.6 + memory) * speed; });
    halo.material.opacity = 0.25 + memory * 0.5 + pulseT * 0.4;
    core.material.color.copy(tmpColor.set(0xffe2b0).lerp(CYAN, 1 - memory));
    pulseT = Math.max(0, pulseT - dt * 1.6);

    // Poussière : légère dérive
    dust.rotation.y = Math.sin(t * 0.03) * 0.08;
    dust.position.y = Math.sin(t * 0.2) * 0.2;

    // Couloir
    if (corridor) {
      corridor.panels.forEach((p) => {
        const u = p.userData;
        p.position.y = u.baseY + Math.sin(t * 0.8 + u.phase) * 0.06 + (p === hovered ? 0.18 : 0);
        p.scale.setScalar(lerp(p.scale.x, p === hovered ? 1.08 : 1, k * 3));
        // Une fiche qu'on traverse s'efface (au lieu de boucher l'écran) : nette à 1,9 m et plus (la rangée lue est à ~3,5 m), nulle à 0,4 m.
        const f = Math.min(1, Math.max(0, (camera.position.z - p.position.z - 0.4) / 1.5));
        p.material.opacity = u.op * f;
        p.children[0].material.opacity = p.children[0].userData.op * f;
        p.visible = f > 0;
      });
      corridor_portal?.userData.spin.forEach((m, i) => { m.rotation.z += dt * (i ? -0.2 : 0.3) * speed; });
    }

    // Distorsion temporelle (warp)
    if (warpT >= 0) {
      warpT += dt / 1.2;
      const w = Math.sin(Math.min(warpT, 1) * Math.PI);
      camera.fov = (innerWidth < 700 ? 72 : 60) + w * 50;
      camera.updateProjectionMatrix();
      dust.scale.z = 1 + w * 12;
      if (warpT >= 1) {
        warpT = -1; dust.scale.z = 1; resize();
        const r = warpResolve; warpResolve = null; r?.();
      }
    }

    renderer.render(scene, camera);
  }
  // Le canvas n'est affiché que sur la vue 3D du musée (CSS) : ailleurs, aucune image n'est calculée.
  function sync() {
    const go = shown && !document.hidden;
    if (go === running) return;
    running = go;
    if (go) { clock.getDelta(); frame(); } else cancelAnimationFrame(raf);
  }
  new IntersectionObserver(([e]) => { shown = e.isIntersecting; sync(); }).observe(canvas);
  document.addEventListener("visibilitychange", sync);

  setMode("entree");
  return { setMode, setMemory, setFocus, pulse, warp, buildCorridor, setProgress, disposeCorridor, yearAt };
}

// ------------------------------------------------------------ Textures procédurales
function glowTexture() {
  const c = document.createElement("canvas"); c.width = c.height = 128;
  const g = c.getContext("2d");
  const grd = g.createRadialGradient(64, 64, 0, 64, 64, 64);
  grd.addColorStop(0, "rgba(255,255,255,1)"); grd.addColorStop(0.25, "rgba(255,255,255,.45)"); grd.addColorStop(1, "rgba(255,255,255,0)");
  g.fillStyle = grd; g.fillRect(0, 0, 128, 128);
  const t = new THREE.CanvasTexture(c); t.colorSpace = THREE.SRGBColorSpace; return t;
}

function textTexture(text, { w = 512, h = 128, font = "600 48px sans-serif", color = "#fff", glow = null } = {}) {
  const c = document.createElement("canvas"); c.width = w; c.height = h;
  const g = c.getContext("2d");
  g.font = font; g.fillStyle = color; g.textAlign = "center"; g.textBaseline = "middle";
  if (glow) { g.shadowColor = glow; g.shadowBlur = 18; }
  g.fillText(text, w / 2, h / 2);
  const t = new THREE.CanvasTexture(c); t.colorSpace = THREE.SRGBColorSpace; t.anisotropy = 4; return t;
}

const WING_LABEL = { innovation: () => "INNOVATION", decouverte: () => L("DÉCOUVERTE", "DISCOVERY"), aventure: () => L("AVENTURE", "ADVENTURE") };
function panelTexture(item, annee, past, clarte) {
  const W = 580, H = 360;
  const c = document.createElement("canvas"); c.width = W; c.height = H;
  const g = c.getContext("2d");
  const wing = "#" + WING_HEX[item.aile].toString(16).padStart(6, "0");
  g.fillStyle = past ? "#E7DDC8" : "#F8F3E8"; g.fillRect(0, 0, W, H);
  g.strokeStyle = wing; g.globalAlpha = 0.9; g.lineWidth = 3;
  g.beginPath(); g.moveTo(0, 30); g.lineTo(0, 0); g.lineTo(30, 0); g.moveTo(W, H - 30); g.lineTo(W, H); g.lineTo(W - 30, H); g.stroke();
  g.globalAlpha = 1;
  g.font = "600 22px IBM Plex Mono, monospace"; g.fillStyle = wing; g.textBaseline = "top";
  g.fillText(`${annee} · ${WING_LABEL[item.aile]?.() || ""}`, 30, 30);
  g.font = "500 40px Fraunces, system-ui, sans-serif"; g.fillStyle = "#1C1A17";
  wrap(g, item.titre, 30, 84, W - 60, 48, 4);
  if (!past) {
    // Les mots du terminal, sur toute la largeur (police réduite si la phrase dépasse), la jauge dessous.
    const etat = fadeLabel(clarte);
    let fs = 20;
    do g.font = `500 ${fs}px IBM Plex Mono, monospace`; while (g.measureText(etat).width > W - 60 && --fs > 12);
    g.fillStyle = "#6B6255"; g.fillText(etat, 30, H - 66);
    g.fillStyle = "rgba(28,26,23,.15)"; g.fillRect(30, H - 34, W - 60, 6);
    g.fillStyle = wing; g.fillRect(30, H - 34, (W - 60) * clarte, 6);
  }
  const t = new THREE.CanvasTexture(c); t.colorSpace = THREE.SRGBColorSpace; t.anisotropy = 4; return t;
}
function wrap(g, text, x, y, maxW, lh, maxLines) {
  const words = String(text).split(/\s+/);
  let line = "", n = 0;
  for (const w of words) {
    const test = line ? line + " " + w : w;
    if (g.measureText(test).width > maxW && line) {
      g.fillText(line, x, y + n * lh); n++; line = w;
      if (n >= maxLines) return;
    } else line = test;
  }
  if (line) g.fillText(line, x, y + n * lh);
}
