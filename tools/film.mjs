// Records the site's film (/passe) in Chrome as a visitor sees it, cut from the first memory to the jump to /futur/2031,
// so the terminal plays the same film (mpv --vo=tct, mplayer -vo caca) as the site. Re-run it whenever the film changes.
//   PORT=8047 VOTES_PATH=/tmp/fresh.json cargo run --release        (fresh seed votes: the leaders the site starts with)
//   cd <empty temp folder> && npm i playwright-core@1 && npx playwright-core install ffmpeg
//   node <repo>/tools/film.mjs http://localhost:8047 film.mp4        (needs Chrome and ffmpeg)
//   npx wrangler r2 object put mnemosyne-2046-img/film.mp4 --file film.mp4 --content-type video/mp4 --remote
import { createRequire } from "node:module";
import { execFileSync } from "node:child_process";
import fs from "node:fs";

const [base = "http://localhost:8047", out = "film.mp4"] = process.argv.slice(2);
const { chromium } = createRequire(process.cwd() + "/")("playwright-core"); // installed in the folder it runs from
const dir = fs.mkdtempSync("film-");
const browser = await chromium.launch({ channel: "chrome" });
const ctx = await browser.newContext({ viewport: { width: 1280, height: 720 }, recordVideo: { dir, size: { width: 1280, height: 720 } }, locale: "fr-FR" });
const t0 = Date.now();
const page = await ctx.newPage();
await page.goto(base + "/passe");
await page.waitForSelector(".expo-card.on", { timeout: 20000 });
const start = (Date.now() - t0) / 1000 - 0.2;
await page.waitForURL(/\/futur\/2031/, { timeout: 120000 });
const end = (Date.now() - t0) / 1000 - 0.1;
const raw = await page.video().path();
await ctx.close();
await browser.close();
execFileSync("ffmpeg", ["-v", "error", "-y", "-ss", String(start), "-to", String(end), "-i", raw,
  "-vf", "scale=960:540:flags=lanczos,fps=25", "-c:v", "libx264", "-preset", "slow", "-crf", "26",
  "-pix_fmt", "yuv420p", "-movflags", "+faststart", "-an", out], { stdio: "inherit" });
fs.rmSync(dir, { recursive: true });
console.log(`${out}: ${(end - start).toFixed(1)} s`);
