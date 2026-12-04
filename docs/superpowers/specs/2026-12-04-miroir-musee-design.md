# The mirror ending and a paper Musée — short design

**Why:** the subject asks for a surprise at the end of the visit: a last door « Découvrez la plus grande réussite de 2046 »
opens on a mirror, because humans invented the technologies, overcame the catastrophes and rebuilt the world through
intelligence and solidarity; then a reminder that we are still in 2026 and can help build that future. Technology is a
tool; humans are the actors. Separately, the /musee page did not look like the rest of the site (dark neon-era 3D
corridor by default, a plain grid of empty boxes in the list view).

**Decided with the user (2026-12-04, 05:00):**
- Mirror A, symbolic: an oval silvered glass with « Vous. » and the visitor's own choices reflected in it. No camera.
- The door sits at the end of the bilan (once all 4 votes are cast) and at the bottom of the Musée after 2046.
  It opens a new page `/miroir`, which also gets a curl version (« curl-moi ça »).
- The Musée opens on the paper view on every screen; its cards become taped archive cards like the vote pages; the 3D
  corridor stays as an option and takes paper colours.
- Every detail of the subject's closing paragraph must appear on the site, including « Le temps presse ».

**Approaches considered:** a camera mirror (real reflection, opt-in) was rejected: permission prompt in front of the
jury, nothing on devices without a camera or in curl. Putting the mirror inside the bilan page (no new path) was rejected:
the Musée needs the same door, and a page of its own gets its own curl screen.

**Page `/miroir`:** a closed door with the inscription; « Entrer » opens it (door swing, skipped under reduced motion,
then focus on the mirror heading). Behind it: the mirror, a museum label (« 2046 · L'être humain », « Inv. 2046-Vous »),
the visitor's choices from localStorage shown as reflections that resolve into readable text, then the message: why a
mirror; « Nous sommes en 2026. Le temps presse. »; technology is a tool, you are the actor of change; links to the guided
tour and the Musée. FR/EN through L(). No API change: titles come from /api/futur.

**Non-goals:** no camera, no new API fields, no new dependency, no change to votes or content.

**Order if time runs short:** mirror + doors + curl screen + « Le temps presse », then the Musée paper view, then the 3D
colours.

**Left to the builder:** exact look of the door and glass, as long as it is the paper archive world and readable.
