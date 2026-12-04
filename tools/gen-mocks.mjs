// Regenerates web/mock/*.json (fr) and *.en.json (en) from a running Rust server, so the demo mode
// shows exactly what the server shows. Start the server with fresh seed votes first, e.g.:
//   PORT=8047 VOTES_FILE=/tmp/fresh.json ./server/target/release/mnemosyne
//   node tools/gen-mocks.mjs http://localhost:8047
import fs from "node:fs";
const base = process.argv[2] || "http://localhost:8080";
const musee = JSON.parse(fs.readFileSync("data/musee.json", "utf8"));
const get = (p) => fetch(base + p).then((r) => { if (!r.ok) throw new Error(`${p}: ${r.status}`); return r.json(); });
for (const lang of ["fr", "en"]) {
  const q = lang === "en" ? "?lang=en" : "";
  const sfx = lang === "en" ? ".en" : "";
  const write = (name, v) => fs.writeFileSync(`web/mock/${name}${sfx}.json`, JSON.stringify(v, null, 2) + "\n");
  write("passe", await get("/api/passe" + q));
  write("futur", await get("/api/futur" + q));
  write("chemins", Object.fromEntries(musee.futur.flatMap((s) => s.options.map((o) => [o.id, lang === "en" ? o.en?.chemin || o.chemin : o.chemin]))));
}
console.log("mocks ok");
