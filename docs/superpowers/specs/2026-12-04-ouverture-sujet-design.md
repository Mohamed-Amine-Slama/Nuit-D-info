# Opening that follows the national subject — short design

**Why:** the site drifted from the subject's story. In the subject you type anything into an obscure AI, get
projected twenty years ahead, see the future's achievements, and are thrown back to 2026 as the presentation
video ends, with memories that are already fading. The museum must also speak the subject's vocabulary
(visites guidées, salles thématiques, expositions permanentes ou éphémères).

**Decided with the user (2026-12-04):**
- Identity: A · Archive papier (the existing cream paper and ink), kept everywhere.
- The entrance stays the obscure AI prompt: you type anything, Enter, the existing warp projects you.
- The film `/passe` plays 2006 → 2026 (the 17 real achievements), then 2030 → 2046 (the leading future of each
  year, "the futures glimpsed"). About 55 s, pause and skip as today.
- The film ends with a glitch (≈ 0.9 s), then black, then « Retour en 2026. Vos souvenirs du futur s'effacent
  déjà. » and « À vous de décider lesquels survivront. » for about 3 s, then the visit continues at
  `/futur/2030` on its own. Skip and Escape jump to that ending. Reduced motion: no glitch, no film, a static
  list and the same two lines with a button.
- Renaming, text only, on the site and in curl: the past is the « Exposition permanente », the futures the
  « Exposition éphémère · s'efface », the five votes the « Visite guidée », the three wings the
  « Salles thématiques ». Menu labels (Le Passé, Le Futur, Le Musée) and paths stay, since they are the
  curl commands.

**Non-goals:** no change to the API, the votes or the content; the 3D corridor stays as it is; no sound.

**Approaches considered:** a real video file (not bilingual, does not follow the content; rejected) against
the film built in the page from `/api/passe` and `/api/futur` (chosen).

**Left to the builder:** the glitch's exact look, as long as it fits the paper world and is cut under reduced
motion.
