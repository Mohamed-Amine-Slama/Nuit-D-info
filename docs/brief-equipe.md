# Team brief: Mnémosyne 2046 (Nuit de l'Info 2026)

You are helping our team build a web app during the Nuit de l'Info 2026 (Thursday 3 Dec, 16:39 → Friday 4 Dec, 08:01). Read this whole brief before you answer. It is the plan the whole team shares, so stick to it. If something in it blocks you, say so instead of quietly changing it. This matters most for the API contract: another teammate builds the server against it.

## What we're building

**Mnémosyne 2046, the museum of memories from the future.**

Our national subject: "le musée des réussites de l'Humanité (2006 → 2046)". The story from the subject: we typed anything into the prompt of an obscure AI and were sent 20 years into the future. We saw humanity's great achievements, then came back to 2026. Those memories of the future are now fading. The museum must be open to everyone and should make people want to build that future.

**Pitch: a museum of the future that only stays clear as long as visitors choose it.**

Everything follows four principles: the years 2006 → 2046, innovations, scientific discoveries, and memorable human adventures. The last three are the museum's three **wings** (ailes): `innovation`, `decouverte`, `aventure`.

About the name: Mnemosyne is the Greek goddess of memory and mother of the Muses, and the word "museum" comes from the Muses.

## The visitor's journey (page paths)

The journey follows the subject's story: an obscure AI projects you twenty years ahead, you see the future's achievements, then you are thrown back to 2026 with memories that are already fading. The museum uses the subject's words: the past is the « Exposition permanente », the futures the « Exposition éphémère · s'efface », the four votes the « Visite guidée », the three wings the « Salles thématiques ».

1. **Entrance `/`**: « Notre IA quantique la plus avancée. Imprévisible. », with the warning « ⚠ Ne lui parlez pas de voyage dans le temps. » and a chat. Whatever the visitor writes, the AI answers « Voulez-vous me poser une question sur le voyage dans le temps ? ». As soon as the visitor asks about time travel (or answers yes), the time-travel transition starts and the film follows. There is no real language model: the reply is fixed, and the typed text is never sent or stored.
2. **The film `/passe`**: about 55 s, with pause and skip, built in the page from `/api/passe` and `/api/futur`. It plays the 17 real achievements from 2006 to 2026 (the permanent exhibition), then the leading future of each year from 2031 to 2046 (the futures glimpsed). It ends like the subject's video: the film glitches, everything turns black, and « Retour en 2026. Vos souvenirs du futur s'effacent déjà. » then « Le temps presse : à vous de décider lesquels survivront. » stay for a few seconds before the visit continues at `/futur/2031`. With reduced motion there is no film or glitch: a list, the two sentences and a button. **The terminal plays the same film:** in curl, `/`, `/passe` and `/voyage` show `mpv --vo=tct --really-quiet ADRESSE/film.mp4`, and the same file piped through curl into `mplayer -vo caca`. `/film.mp4` redirects to a recording of this film on R2, made by `tools/film.mjs`. If you change the film, record and upload it again (the steps are at the top of that script), or the two versions drift apart.
3. **The guided tour `/futur`, then `/futur/2031` … `/futur/2046`**: four steps, one theme each: 2031 Éducation (school and work go fully online), 2036 Eau (after deadly droughts, graphene makes seawater drinkable), 2041 Alimentation (smart vertical farms double production and save water), 2046 Santé (a gene therapy repairs our cells and cures diseases). Each idea is option one of its year and starts in the lead; two other futures on the same theme complete the vote.
   - At each step the visitor picks 1 of 3 achievements, always one per wing: `a` = innovation, `b` = découverte, `c` = aventure.
   - **Every choice is a vote.** After voting, show the current vote shares and the visitor's « Votre chemin » (see the fading mechanic), then move on to the next step.
   - **Show the recent votes** (`derniers_votes` in `/api/futur`) on `/futur` and on each step page, for example « il y a 8 s · depuis un terminal · 2046 → La thérapie génique qui guérit tout ». Refresh them every 5 s. A vote made with curl must appear on the site within seconds: the jury checks this.
   - Allow one vote per step per browser: remember the votes in localStorage, as `{ "2031": "a", ... }`. If the visitor already voted on a step, show the results and let them continue.
4. **Your 2046 `/futur/bilan`**: the visitor's own path, read from localStorage, side by side with the collective future, which is the most-voted option at each step.
5. **The museum `/musee`**: the whole corridor.
   - One row per year from 2006 at the top to 2046 at the bottom, with three lanes (one per wing).
   - Past exhibits are sharp. A glowing line marks 2026. Below it come the future options, faded according to their votes.
6. **One exhibit `/expo/:id`**: year, wing, title and text. Future exhibits also show their vote bar and the vote button, plus « Le chemin » when it's revealed.

## The fading mechanic (the heart of the idea)

- **Past exhibits** (2026 and earlier) are always fully readable.
- **Every future option has a clarity** (`clarte`, from 0 to 1), which the server works out from the votes. The most-voted option of a step has clarity 1. The others get their votes divided by the leader's votes, never below 0.15.
- **Low clarity means missing letters.** The server returns `texte_efface`, the text with some letters replaced by ░ ▒ ▓ █. Always display `texte_efface`, and **never fade text yourself in the browser**: the server's terminal version shows exactly the same letters, and the two must match. Titles stay fully readable.
- **The web adds visual fading:** drive blur, greyscale and opacity from a CSS variable, for example `style="--clarte: 0.37"`.
- **« Le chemin »:** the leading option of each step (clarity 1) reveals 3 short steps: what we can start doing in 2026 to get there. Show it on the exhibit page and on the bilan.
- **« Votre chemin »:** right after a vote, the server also reveals the chemin of the option the visitor chose, even if it isn't leading. Show it as their reward. The shared views don't change: there, only the leader shows its chemin.
- **Votes fade too.** Each vote loses half its weight every 6 hours, on top of 2 to 5 starting votes per option. So the museum slowly forgets: someone visiting two days after another person finds it as fresh as they did, and every vote moves the result by the same amount.
- **What it means:** a future stays clear only if people keep choosing it. Futures nobody chooses fade away.

## Architecture: who does what

- **One Rust server**, built by our server teammate, owns the content, the votes and the fading. It serves:
  - the JSON API below;
  - a plain-text terminal version of every page for `curl`. That's a separate challenge, « curl-moi ça ». You don't build it, but it's why the server owns all the logic and why page paths must match the list above;
  - **our front-end files, at the same address.**
- **The front-end (us):** a single-page app, meaning one `index.html` and client-side routing with the History API, using the real paths above. The server returns `index.html` for every path that isn't `/api/...` or a file.
  - Plain HTML/CSS/JS is fine. A framework works too, as long as it builds to static files. Put the build output in `web/`.
  - Until the server is running, work from mock JSON files with exactly the shapes below.

## API contract (don't change it without telling the server teammate)

```
GET  /api/passe          → [ PastExhibit, ... ]  sorted by annee
GET  /api/futur          → { "memoire_collective": 0..1, "etapes": [ Step, ... ],
                             "derniers_votes": [ RecentVote, ... ] }
GET  /api/futur/:annee   → Step
POST /api/futur/:annee   body {"choix":"a"}  (Content-Type: application/json)
                         → the updated Step; the chosen option also carries its chemin
                         errors: 400 bad choice · 404 unknown year · 429 voting too fast
GET  /api/expo/:id       → PastExhibit or FutureOption

Add ?lang=en to any of these for the English texts (titre, texte_efface, chemin). The shapes stay the same.
```

```json
PastExhibit:  { "id": "smartphone-2007", "annee": 2007, "aile": "innovation",
                "titre": "Le smartphone", "texte": "…", "image": null }

Step:         { "annee": 2031, "options": [ FutureOption, FutureOption, FutureOption ] }

FutureOption: { "id": "graphene-eau-2036", "annee": 2036, "lettre": "a", "aile": "innovation",
                "titre": "Le graphène rend l'eau de mer potable",
                "texte_efface": "En 2░30, une ét▓ile mini█ture a allumé…",
                "votes": 31, "part": 0.31, "clarte": 0.65, "chemin": null }

RecentVote:   { "annee": 2046, "lettre": "b", "titre": "La thérapie génique qui guérit tout",
                "source": "terminal", "il_y_a_s": 8 }
```

- `part` is this option's share of the step's votes (0..1).
- `clarte` is the clarity as defined above.
- `votes` is the option's current weight, rounded: its starting votes plus the real votes, each faded by its age.
- `chemin` is an array of 3 strings for the leading option, `null` for the others. In the response to a vote, the option just chosen has its chemin too.
- `derniers_votes` holds the last 8 votes, newest first. `source` is `"terminal"` (curl) or `"site"`, and `il_y_a_s` is how many seconds ago.
- `titre` in `derniers_votes` is in the reader's language, whatever language the voter used.
- `memoire_collective` is the average `clarte` of all 15 future options. Show it in the header, as in "Mémoire collective : 41 %".
- The server starts each option at 2 to 5 votes, so nothing is empty at launch.

## All paths (site, curl and API)

One address serves everything (routes in `src/pages.rs` and `src/api.rs`). For each page path the server checks who is asking. curl, Wget and HTTPie (by User-Agent), and any client whose `Accept` header doesn't include `text/html`, get the terminal version: 80 columns wide, in colour. Browsers get `index.html`, and the site's router (`web/js/app.js`) takes over. Add `?format=text` or `?format=html` to force one or the other.

| Path | Method | In a browser (the site) | With curl (`curl -sL ADRESSE/path`) |
|---|---|---|---|
| `/` | GET | Entrance: the quantum AI, then the film | Banner, pitch, collective memory, list of commands and the film commands (lines appear over 1.5 s) |
| `/passe` | GET | The film, about 55 s | Timeline of the 17 real achievements, 2006 → 2026, ending on « Le temps presse » (lines appear over 1.5 s) |
| `/futur` | GET | The guided tour: 4 steps, vote shares, recent votes | The 4 steps with their vote bars (★ = leading) and the last 5 votes |
| `/futur/2031`, `/futur/2036`, `/futur/2041`, `/futur/2046` | GET | One step: 3 futures to choose from | The 3 futures: faded text, shares, « Le chemin » of the leader, the vote command |
| the same 4 paths | POST | Redirects to the step page (the site votes through `/api`) | Vote: `curl -sL -d "choix=a" ADRESSE/futur/2031` (`a`, `b` or `c`). Shows the share before → after, then « Votre chemin ». Errors: 400 missing or bad choice, 404 unknown year, 429 voting too fast (one vote every 3 s per step) |
| `/futur/bilan` | GET | Your 2046: your path next to the collective future | The leading future of each step, its share and its chemin |
| `/musee` | GET | The museum corridor | The corridor as a table: years × the 3 wings, the 2026 line, then the futures with their vote bars |
| `/miroir` | GET | The last door: the mirror ending | The same door and mirror, as text |
| `/expo/:id` | GET | One exhibit | One exhibit as a museum label. Future ones add their clarity, « Le chemin » and the vote command |
| `/voyage` | GET | No page (the site has no route for it) | Time-travel animation, redrawn in place, under 3 s |
| `/film.mp4` | GET | 307 redirect to the film on R2 | The same redirect. `mpv --vo=tct --really-quiet ADRESSE/film.mp4` plays it in the terminal |
| `/api/passe`, `/api/futur`, `/api/futur/:annee`, `/api/expo/:id` | GET, and POST on `/api/futur/:annee` to vote | JSON, see the API contract above | The same JSON |

Any other path serves the matching file from `web/` (JS, CSS, images). If there's none, a browser gets `index.html`, and curl gets a « Ce souvenir n'existe pas (encore). » screen with the list of commands, with status 404.

The 29 ids for `/expo/:id` and `/api/expo/:id`:

- **Past (17):** `smartphone-2007`, `mpesa-2007`, `boson-higgs-2012`, `crispr-2012`, `saut-stratosphere-2012`, `fusee-reutilisable-2015`, `ondes-gravitationnelles-2015`, `drones-sang-2016`, `solar-impulse-2016`, `grotte-thailande-2018`, `trou-noir-2019`, `change-4-2019`, `arn-messager-2020`, `alphafold-2020`, `ingenuity-2021`, `james-webb-2022`, `chandrayaan-3-2023`.
- **Future (12):** `apprendre-en-ligne-2031`, `secret-memoire-2031`, `ecole-du-monde-2031`, `graphene-eau-2036`, `eau-sous-la-mer-2036`, `caravane-eau-2036`, `ferme-verticale-2041`, `ble-sans-engrais-2041`, `recolte-desert-2041`, `organes-imprimes-2046`, `traitement-genetique-2046`, `hopitaux-flottants-2046`.

## Content (one person writes it now)

All the content lives in one file, `data/musee.json`, which the server reads:

```json
{
  "passe": [ { "id", "annee", "aile", "titre", "texte", "image", "en": { "titre", "texte" } } ],
  "futur": [ { "annee": 2031, "options": [ { "id", "lettre", "aile", "titre", "texte", "chemin": ["…","…","…"],
                                             "en": { "titre", "texte", "chemin": ["…","…","…"] } } ] } ]
}
```

- Every item needs its `en` block. The server refuses to start without it, and the English texts have the same length limits.
- Photos live in `web/img/<id>.webp`, with their credits in `web/img/credits.json`. A past item points to its photo in `image`.

- **Length limits** (the terminal version is 80 columns wide): `titre` 40 characters at most, `texte` 280 characters (2–3 sentences), each `chemin` step 60 characters.
- **All visible text is in French.**
- **Past:** about 12 real achievements from 2006–2026, roughly 4 per wing, chosen from all over the world. Check every date before using it. Candidates:
  - Innovations: smartphone (2007), M-Pesa mobile money in Kenya (2007), first landing of a reusable orbital rocket (2015), Zipline's drone delivery of blood in Rwanda (2016), mRNA vaccines (2020), generative AI for the public (2022).
  - Discoveries: Higgs boson (2012), CRISPR-Cas9, by Charpentier and Doudna (2012), gravitational waves (detected 2015), first image of a black hole (2019), AlphaFold predicts protein structures (2020), first James Webb images (2022).
  - Adventures: Baumgartner's stratospheric jump (2012), Solar Impulse 2 flies round the world on solar power (2016), Thai cave rescue (2018), Chang'e 4 lands on the far side of the Moon (2019), Ingenuity's first flight on Mars (2021), Chandrayaan-3 lands near the Moon's south pole (2023).
- **Future:** 5 steps × 3 options = 15 invented achievements, one per wing at each step. They should be hopeful and plausible, set all over the world, and each one needs its 3-step `chemin`.
- **Images:** optional. Use our own, or free-licensed images with credit, stored in `web/img/`.
- **No shocking content, and no free text from visitors anywhere.**

## Look and feel

- A museum at night:
  - the past in warm colours, sharp;
  - the 2026 line as a glowing portal;
  - the future in night blue and cyan, with faded cards.
- Show faded text in a monospace font, so ░▒▓█ line up.
- **Accessible to as many people as possible**, since the subject asks for it:
  - keyboard navigation and good contrast;
  - `lang="fr"`;
  - `prefers-reduced-motion` skips the animations;
  - screen-reader labels such as « Souvenir effacé à 63 % ».
- **On phones,** the three lanes stack into one column, and each card carries its wing's colour.

## Constraints and priorities

- **Deadline 08:01.** The site must stay online until 11 December. No login anywhere.
- **If time runs short, build in this order:**
  1. `/futur` voting working end to end with the server;
  2. the `/musee` corridor;
  3. the `/passe` intro animation;
  4. the entrance prompt, `/futur/bilan` and polish.
