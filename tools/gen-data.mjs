import fs from "node:fs";
import { PASSE } from "./passe.js";
const src = fs.readFileSync("/home/claude/canvas/data.js", "utf8");
const { FUTUR, BASE_VOTES, mockEfface } = new Function(src + "; return { FUTUR, BASE_VOTES, mockEfface };")();
const len = (s) => [...s].length;
for (const p of PASSE) { if (len(p.titre) > 40 || len(p.texte) > 280) throw new Error("trop long: " + p.id + " " + len(p.texte)); }
fs.writeFileSync("data/musee.json", JSON.stringify({
  passe: PASSE,
  futur: FUTUR.map((s) => ({ annee: s.annee, options: s.options.map(({ id, lettre, aile, titre, texte, chemin }) => ({ id, lettre, aile, titre, texte, chemin })) }))
}, null, 2) + "\n");
// Mocks : exactement les formes du contrat. texte_efface pré-calculé ici (simule le serveur).
fs.writeFileSync("web/mock/passe.json", JSON.stringify([...PASSE].sort((a, b) => a.annee - b.annee), null, 2) + "\n");
const etapes = FUTUR.map((s) => {
  const v = BASE_VOTES[s.annee], max = Math.max(v.a, v.b, v.c), tot = v.a + v.b + v.c;
  return { annee: s.annee, options: s.options.map((o) => {
    const n = v[o.lettre], clarte = Math.max(0.15, Math.round((n / max) * 100) / 100);
    return { id: o.id, annee: s.annee, lettre: o.lettre, aile: o.aile, titre: o.titre,
      texte_efface: mockEfface(o.texte, clarte), votes: n, part: Math.round((n / tot) * 10000) / 10000,
      clarte, chemin: n === max ? o.chemin : null };
  }) };
});
const all = etapes.flatMap((e) => e.options);
const memoire_collective = Math.round((all.reduce((a, o) => a + o.clarte, 0) / all.length) * 100) / 100;
fs.writeFileSync("web/mock/futur.json", JSON.stringify({ memoire_collective, etapes }, null, 2) + "\n");
fs.writeFileSync("web/mock/chemins.json", JSON.stringify(Object.fromEntries(FUTUR.flatMap((s) => s.options.map((o) => [o.id, o.chemin]))), null, 2) + "\n");
console.log("ok", PASSE.length, all.length, memoire_collective);
