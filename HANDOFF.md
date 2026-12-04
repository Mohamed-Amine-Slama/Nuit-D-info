# Mnémosyne 2046 · état du front-end (passage à Claude Code)

Briefs de référence : le brief d'équipe (source de vérité) + « DESIGN UPGRADE » (Three.js).
Contrat API inchangé. Votes en localStorage sous la clé `mnemosyne-votes`, format { "2031": "a", ... }.

## Fait
- web/mock/*.json : réponses aux formes exactes du contrat (texte_efface pré-calculé, votes de départ). tools/gen-mocks.mjs les régénère depuis le serveur.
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
- FR/EN : bouton dans l'en-tête ; français par défaut.
- Design : grain, halo du curseur, projecteur + inclinaison 3D des cartes, titres qui se décodent, glitch de l'année,
  onde de choc au vote, compteurs, réponse tapée de l'IA à l'entrée (web/js/fx.js + fin de style.css). Coupé en mouvement réduit.
- Animations-signature (fin de style.css « MOUVEMENTS-SIGNATURE ») : au vote, les lettres retrouvées se recondensent
  (effaceHTML compare l'ancien et le nouveau texte_efface : aucun caractère n'est changé, seuls les blocs ░▒▓█ sont enveloppés) ;
  pixels morts qui grésillent ; années en compteur à rouleaux ; le passé projeté comme un vieux film (perforations, rayures,
  photos qui se développent) ; lettres tapées aspirées par l'orbe ; traînée de glyphes du curseur ; « le chemin » qui se trace ;
  portail 2026 qui se déchire ; « +1 % » sur l'anneau de mémoire.
- Corrigé : timeline du passé sur écrans bas, en-tête mobile sur deux lignes.

## Lancer
    cargo run --release                     # depuis la racine : http://localhost:3000 (site, API et version curl)
    # variables : PORT, WEB_DIR=web, VOTES_PATH=data/votes.json
    curl -sL localhost:3000/futur/2031      # version texte (« curl-moi ça »)
    mpv --vo=tct --really-quiet http://localhost:3000/film.mp4   # le film du site dans le terminal (redirigé vers R2)
    cargo test
    node tools/gen-mocks.mjs http://localhost:8047   # régénère web/mock/*.json depuis un serveur aux votes de départ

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
- Passé : le champ `image` du contrat est rempli dans data/musee.json. Futurs : pas de photo pour l'instant, et aucune
  requête n'est faite pour eux.
- Session 5 : les photos ne sont plus servies par notre serveur. Elles sont sur Cloudflare R2, bucket `mnemosyne-2046-img`
  (compte Cloudflare de Mohamed Amine, région WEUR), accès public https://pub-0b8ba08cf2734622bf6403b322e68d97.r2.dev/,
  recompressées en 1000 px / WebP qualité 70 (2,25 Mo → 1,33 Mo), cache navigateur 1 semaine. `imgOf()` dans ui.js
  garde seulement le nom de fichier de `image` et le préfixe IMG_BASE. Seul `web/img/credits.json` reste ici.
  Ajouter une photo : `npx wrangler r2 object put mnemosyne-2046-img/<id>.webp --file <fichier> --content-type image/webp --remote`.
- Le film dans le terminal : `film.mp4` sur le même bucket est l'enregistrement du film du site (`/passe`, 63 s, 960×540,
  H.264, 2,4 Mo, sans son), fait par `tools/film.mjs` (Chrome + ffmpeg, mode d'emploi en tête du fichier). `/film.mp4`
  redirige vers R2 ; `/`, `/passe` et `/voyage` en curl donnent `mpv --vo=tct --really-quiet ADRESSE/film.mp4` et
  `curl -sL ADRESSE/film.mp4 | mplayer -vo caca -`. À réenregistrer dès que le film du site change (texte de fin, cartes).
- Les photos des futurs pâlissent avec `--clarte` (gris, flou, papier qui mange l'image) : une photo nette = un futur choisi.
- L'artefact 3D de la page d'exposition est remplacé par le tirage photo encadré.

## Reprise (session 5) · un seul serveur
- Le serveur Rust à la racine du dépôt (déployé sur Railway) sert le site, l'API et la version curl. Le second serveur `server/`
  a été retiré : il faisait doublon. Contenu : celui de data/musee.json à la racine (17 réussites, 15 futurs), traduit en anglais
  (bloc "en" par souvenir ; l'API répond en anglais avec ?lang=en ; la version curl reste en français).
- 21 des 27 photos ont été renommées vers nos ids quand le sujet correspond ; les 6 autres ont été retirées, avec leurs crédits.
  Sans photo : mpesa, crispr, fusée réutilisable, Chang'e 4, AlphaFold, Chandrayaan-3, dépistage, Atlantique, enzymes,
  ville circulaire, classe en orbite (le cadre photo se retire tout seul).
- Pages futur et étape : registre « Derniers votes » (un vote curl y apparaît en quelques secondes, rafraîchi toutes les 5 s)
  et « Votre chemin » sur l'option choisie quand elle n'est pas en tête. En tête = clarte 1 (`isLead` dans ui.js).
- Contrat de l'API : docs/brief-equipe.md.

## Retour au sujet (session 5, suite)
- Le parcours suit l'histoire du sujet : l'entrée présente notre IA quantique avec l'avertissement « Ne lui parlez pas de voyage dans le temps » ; elle répond à tout « Voulez-vous me poser une question sur le voyage dans le temps ? » et la question interdite (ou un oui) lance le voyage (sans vrai modèle de langage). Le musée n'apparaît qu'après le film : sur la page de l'IA, pas de logo, de menu, de jauge ni de mot « musée » (titre d'onglet « IA quantique », barre réduite à FR/EN par CSS sur body[data-route="entree"]) ; le film /passe joue
  les 17 réussites réelles puis le futur en tête de chaque année, et finit par un glitch, le noir, « Retour en 2026. Vos
  souvenirs du futur s'effacent déjà. » puis la visite guidée en 2031. Le vocabulaire du sujet est sur le site et en curl :
  exposition permanente, exposition éphémère, visite guidée, salles thématiques.
- Décision et raisons : docs/superpowers/specs/2026-12-04-ouverture-sujet-design.md.
- Le futur a 4 étapes à thème (data/musee.json, ANNEES_FUTUR) : 2031 éducation, 2036 eau (graphène), 2041 alimentation
  (fermes verticales), 2046 santé (thérapie génique). L'idée principale de chaque année est l'option qui part en tête
  (ses votes de départ, tirés de l'id, sont les plus hauts) ; pas encore de photos pour ces 12 futurs.
