# Mnémosyne 2046 · état du front-end (passage à Claude Code)

Briefs de référence : le brief d'équipe (source de vérité) + « DESIGN UPGRADE » (Three.js).
Contrat API inchangé. Votes en localStorage sous la clé `mnemosyne-votes`, format { "2030": "a", ... }.

## Fait
- data/musee.json : 12 réussites réelles 2006–2026 (dates vérifiées) + 15 futurs avec leurs 3 étapes « chemin ». Longueurs vérifiées (titre ≤ 40, texte ≤ 280, chemin ≤ 60).
- web/mock/*.json : réponses aux formes exactes du contrat (texte_efface pré-calculé, votes de départ). tools/gen-data.mjs les régénère.
- web/index.html : coquille SPA, import map Three.js 0.169 (jsDelivr), en-tête flottant + anneau « Mémoire collective ».
- web/css/style.css : système de design complet (palette du brief, Space Grotesk / Inter / JetBrains Mono, panneaux, cartes holographiques, .efface piloté par --clarte, styles de toutes les pages, mobile, prefers-reduced-motion).
- web/js/app.js : routeur History API (chemins réels), transitions, chargement paresseux de la scène 3D avec repli sans WebGL, mise à jour de la mémoire collective.
- web/js/api.js : appels au serveur Rust, bascule automatique sur les mocks si le serveur ne répond pas (badge « Données de démonstration »), stockage des votes.
- web/js/mock.js : simule le serveur en mode démo (recalcule votes/part/clarte/chemin, n'efface jamais de texte).
- web/js/ui.js : gabarit html échappé, ailes, icônes, libellés lecteur d'écran.
- web/js/pages/futur.js : /futur (les 5 jalons).

## Fait (session 2)
- pages/etape.js : chambre de décision, vote POST, erreurs 400/404/429 affichées, localStorage, parts + chemin du leader, suivant/bilan.
- scene.js : modes entree/passe/futur/musee, couloir 3D (panneaux par aile, marqueurs d'années, portail 2026, brouillard chaud → bleu, raycast, bloom léger hors lowPower), warp, pulse.
- pages/musee.js : vue liste (défaut sur mobile / lowPower / sans WebGL / mouvement réduit) + couloir 3D (défilement, flèches ↑↓, HUD de plaques-liens). Préférence mémorisée (clé mnemosyne-vue-musee).
- pages/passe.js : film ≈ 50 s (12 × 4,2 s), pause, passer (ou Échap), portail final ; mouvement réduit = grille statique.
- pages/entree.js, bilan.js, expo.js (artefact 3D filaire par aile).
- Testé en local avec les mocks (serveur Rust absent) : parcours complet sans erreur console.

## Fait (session 3) · serveur Rust, SSR, FR/EN, design
- server/ (Rust, axum) : API du contrat (testée : formes, 400/404 en {"erreur"}, 429 + Retry-After après 10 votes / 10 s / IP),
  votes enregistrés sur disque (VOTES_FILE, départ : data/votes-depart.json), rendu HTML côté serveur de chaque page
  (pages lisibles et vote par formulaire sans JS), version texte 80 colonnes pour curl (« curl-moi ça »).
- FR/EN : bouton dans l'en-tête ; français par défaut. Traductions dans data/musee.json ("en": {titre, texte, chemin}).
  Serveur : ?lang=en, puis cookie lang, puis Accept-Language. Les formes JSON ne changent pas.
- Design : grain, halo du curseur, projecteur + inclinaison 3D des cartes, titres qui se décodent, glitch de l'année,
  onde de choc au vote, compteurs, réponse tapée de l'IA à l'entrée (web/js/fx.js + fin de style.css). Coupé en mouvement réduit.
- Animations-signature (fin de style.css « MOUVEMENTS-SIGNATURE ») : au vote, les lettres retrouvées se recondensent
  (effaceHTML compare l'ancien et le nouveau texte_efface : aucun caractère n'est changé, seuls les blocs ░▒▓█ sont enveloppés) ;
  pixels morts qui grésillent ; années en compteur à rouleaux ; le passé projeté comme un vieux film (perforations, rayures,
  photos qui se développent) ; lettres tapées aspirées par l'orbe ; traînée de glyphes du curseur ; « le chemin » qui se trace ;
  portail 2026 qui se déchire ; « +1 % » sur l'anneau de mémoire.
- Corrigé : timeline du passé sur écrans bas, en-tête mobile sur deux lignes.

## Lancer
    cd server && cargo run --release        # http://localhost:8080 (lancer depuis la racine : voir variables ci-dessous)
    # depuis la racine du dépôt : cargo run --release --manifest-path server/Cargo.toml
    # variables : PORT, WEB_DIR=web, DATA_FILE=data/musee.json, VOTES_FILE=data/votes.json, TRUST_PROXY=1 (derrière un proxy)
    curl localhost:8080/futur/2030          # version texte ; ?lang=en pour l'anglais
    cargo test --manifest-path server/Cargo.toml
    node tools/gen-mocks.mjs http://localhost:8047   # régénère web/mock/*.json depuis un serveur aux votes de départ
Windows : toolchain stable-x86_64-pc-windows-gnu + MinGW (WinLibs) dans le PATH.

## Reste à faire
- Hébergement jusqu'au 11 décembre (garder data/votes.json sur un volume persistant).
- Test sur un vrai téléphone (vérifié seulement en 390 px dans le navigateur) et avec un vrai lecteur d'écran.
- Faire relire les traductions anglaises.

Contrat de page : export default async function ({ el, params, navigate, scene, refreshMemory, lowPower, hasWebGL, isStale }) → { title, cleanup?, ready? }.

Règles : toujours afficher texte_efface tel quel ; clarte seulement pour l'effet visuel (--clarte). Tout texte visible passe par L(fr, en).

## Direction artistique (session 4) · « Archive de musée »
Remplace le look néon. Papier crème + encre, Fraunces (serif) + IBM Plex Mono, fiches d'archive scotchées, une encre par aile
(bleu de Prusse, violet, ocre), rouge tampon pour l'action. Le passé est une salle de projection sombre (film), le couloir 3D
du musée une réserve dans le noir ; ailleurs le canvas 3D est masqué. Effacement = taches d'encre (les caractères ░▒▓█ restent
dans le DOM, seuls leur aspect change). Vote = tampon « CLASSÉ / FILED » ; lettres retrouvées soulignées en rouge.
Ligne 2026 du musée = pointillés de découpe tranchés par des ciseaux. Ancienne feuille néon : non conservée dans le dépôt.

## Images des expositions (session 4)
- 27 photos libres (Wikimedia Commons : NASA, ESA, CERN, NOAA, CDC, Flickr CC…), recadrées en 3:2, WebP, ~2,6 Mo au total :
  `web/img/<id>.webp`. Crédits (auteur, licence, lien source) : `web/img/credits.json`, affichés sous chaque photo
  de la page d'exposition et dans « Crédits photo » en bas du musée. Les licences CC BY-SA s'appliquent aussi aux versions recadrées.
- Passé : le champ `image` du contrat est rempli dans data/musee.json. Futurs : pas de champ ajouté à l'API,
  le front et le rendu serveur utilisent la convention `/img/<id>.webp` (fonction `photo()` dans ui.js, `photo()` dans pages.rs).
- Les photos des futurs pâlissent avec `--clarte` (gris, flou, papier qui mange l'image) : une photo nette = un futur choisi.
- L'artefact 3D de la page d'exposition est remplacé par le tirage photo encadré.
