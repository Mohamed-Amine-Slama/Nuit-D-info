use super::{LARGEUR, barre, centre, couleur, couleur_aile, gras, largeur, pad, tronque, wrap};
use crate::efface::fnv1a;
use crate::musee::{ANNEES_FUTUR, Aile, Musee, Passe};
use crate::votes::{EtapeVue, FuturVue, OptionVue, Source, VoteRecent};
use std::collections::BTreeMap;

const GRIS: u8 = 244;
const PORTAIL: u8 = 51;
const CMD: u8 = 156;
const DEGRADE: [u8; 6] = [159, 51, 45, 39, 33, 63];
const PITCH: [&str; 3] = [
    "De retour de 2046, on a rapporté les réussites de l'Humanité.",
    "Mais ces souvenirs du futur s'effacent : seuls ceux qu'on choisit restent.",
    "Un musée ouvert à toutes et tous, même sans navigateur.",
];

fn glyphe(c: char) -> [&'static str; 5] {
    match c {
        'M' => ["█   █", "██ ██", "█ █ █", "█   █", "█   █"],
        'N' => ["█   █", "██  █", "█ █ █", "█  ██", "█   █"],
        'E' => ["█████", "█    ", "████ ", "█    ", "█████"],
        'O' => [" ███ ", "█   █", "█   █", "█   █", " ███ "],
        'S' => [" ████", "█    ", " ███ ", "    █", "████ "],
        _ => ["█   █", " █ █ ", "  █  ", "  █  ", "  █  "], // Y
    }
}

/// "MNÉMOSYNE" in block letters, 61 columns, with the accent on the É drawn on its own row.
fn banniere_brute() -> Vec<String> {
    let mot: Vec<char> = "MNEMOSYNE".chars().collect();
    let marge = " ".repeat((LARGEUR - 61) / 2);
    let mut rangs = vec![format!("{marge}{}  ▄▀", " ".repeat(2 * 7))];
    for r in 0..5 {
        rangs.push(format!("{marge}{}", mot.iter().map(|c| glyphe(*c)[r]).collect::<Vec<_>>().join("  ")));
    }
    rangs
}

fn colore_banniere(rangs: &[String]) -> Vec<String> {
    rangs.iter().zip(DEGRADE).map(|(l, c)| couleur(c, l)).collect()
}

fn banniere() -> Vec<String> {
    colore_banniere(&banniere_brute())
}

/// Every non-space char becomes noise unless its fixed threshold is under `clarte` (so 1.0 gives the original back).
fn brouille(ligne: &str, clarte: f64, rang: usize) -> String {
    ligne
        .chars()
        .enumerate()
        .map(|(i, c)| {
            let h = fnv1a(&[rang as u8, (i & 0xff) as u8, (i >> 8) as u8]);
            if c == ' ' || ((h % 1000) as f64 / 1000.0) < clarte { c } else { ['░', '▒', '▓'][((h >> 32) % 3) as usize] }
        })
        .collect()
}

/// Time travel: the only screen that redraws in place (\r and cursor-up), about 2.7 s, ending on the clean banner.
pub fn voyage(base: &str) -> Vec<(u64, String)> {
    let mut f = vec![(0, format!("\n  {}\n", couleur(GRIS, "> peux-tu voyager dans le temps ?_")))];
    for (i, annee) in (2026..=2046).enumerate() {
        f.push((if i == 0 { 300 } else { 50 }, format!("\r  {} {}", couleur(PORTAIL, "⟳ voyage temporel…"), gras(&annee.to_string()))));
    }
    f.push((200, format!("\n  {}\n\n", couleur(PORTAIL, "░▒▓█ connexion établie · année 2046 █▓▒░"))));
    let brute = banniere_brute();
    for k in 0..=8 {
        let rangs: Vec<String> = brute.iter().enumerate().map(|(r, l)| brouille(l, k as f64 / 8.0, r)).collect();
        let remonte = if k == 0 { String::new() } else { format!("\x1b[{}A", rangs.len()) };
        f.push((if k == 0 { 0 } else { 120 }, format!("{remonte}{}\n", colore_banniere(&rangs).join("\n"))));
    }
    let mut fin = vec![
        String::new(),
        centre(&gras(&couleur(PORTAIL, "Mnémosyne 2046 · bienvenue dans vos souvenirs du futur")), LARGEUR),
        String::new(),
    ];
    film(&mut fin, base);
    fin.push(String::new());
    fin.push(format!("  {}", gras("La suite, c'est vous qui la choisissez :")));
    commande(&mut fin, "curl -sL ", &format!("{base}/futur"));
    f.push((250, fin.join("\n") + "\n\n"));
    f
}

fn pct(f: f64) -> u32 {
    (f * 100.0).round() as u32
}

fn titre(t: &str, c: u8) -> String {
    let reste = 76usize.saturating_sub(largeur(t) + 4);
    format!("  {}", gras(&couleur(c, &format!("━━ {t} {}", "━".repeat(reste)))))
}

fn portail() -> String {
    let label = " 2026 · AUJOURD'HUI ";
    let n = (76 - largeur(label)) / 2;
    format!("  {}", gras(&couleur(PORTAIL, &format!("{}{label}{}", "═".repeat(n), "═".repeat(n)))))
}

/// A command on one line, or split with a shell continuation when the address is too long.
fn commande(l: &mut Vec<String>, avant: &str, url: &str) {
    let une = format!("{avant}{url}");
    if largeur(&une) + 2 <= LARGEUR {
        l.push(format!("  {}", couleur(CMD, &une)));
    } else {
        l.push(format!("  {}", couleur(CMD, &format!("{avant}\\"))));
        l.push(format!("      {}", couleur(CMD, url)));
    }
}

/// The site's film, recorded by tools/film.mjs and served at /film.mp4, played in the terminal by mpv or MPlayer.
fn film(l: &mut Vec<String>, base: &str) {
    l.push(format!("  {}", gras("LE FILM · le même que sur le site, dans votre terminal (1 min)")));
    commande(l, "mpv --vo=tct --really-quiet ", &format!("{base}/film.mp4"));
    commande(l, "curl -sL ", &format!("{base}/film.mp4 \\"));
    l.push(format!("      {}", couleur(CMD, "| mplayer -really-quiet -cache 8192 -vo caca -")));
    l.push(format!("  {}", couleur(GRIS, "Plus net : un terminal plus grand, ou mpv --vo=kitty / --vo=sixel.")));
}

fn memoire_ligne(m: f64) -> String {
    format!("  {}  {}  {}", gras("Mémoire collective"), couleur(PORTAIL, &barre(m, 30)), gras(&format!("{} %", pct(m))))
}

fn gris_clarte(c: f64) -> u8 {
    if c >= 0.66 { 252 } else if c >= 0.33 { 246 } else { 240 }
}

fn etat_souvenir(c: f64) -> String {
    if c >= 1.0 {
        couleur(120, "✓ souvenir net : c'est l'avenir le plus choisi")
    } else {
        couleur(GRIS, &format!("souvenir effacé à {} %", (100 - pct(c)).max(1)))
    }
}

fn art(a: Aile) -> [&'static str; 5] {
    match a {
        Aile::Innovation => ["   .---.", "  ( ~~~ )", "   \\   /", "    |=|", "    '-'"],
        Aile::Decouverte => ["          *", "     ___ /", "    [___]==o", "     /  \\", "    /    \\"],
        Aile::Aventure => ["     /\\", "    /  \\", "    |()|", "   /|  |\\", "    ^^^^"],
    }
}

pub fn commandes(base: &str) -> Vec<String> {
    let rangs = [
        ("/passe", "La frise du passé · 2006 → 2026"),
        ("/futur", "L'avenir en 4 étapes, et les votes"),
        ("/futur/2031", "Une étape : 3 avenirs, à vous de choisir"),
        ("/futur/bilan", "Le futur que les visiteurs ont choisi"),
        ("/musee", "Le couloir du musée, de 2006 à 2046"),
        ("/miroir", "La dernière porte : la plus grande réussite"),
        ("/expo/graphene-eau-2036", "Un souvenir en détail"),
        ("/voyage", "Le voyage dans le temps (animation, en direct)"),
    ];
    let mut l = vec![
        titre("COMMANDES", 250),
        format!("  Adresse  {}", couleur(CMD, base)),
        format!("  {}", couleur(GRIS, "Ajoutez un chemin à l'adresse :  curl -sL ADRESSE/chemin")),
        String::new(),
    ];
    for (c, d) in rangs {
        l.push(format!("  {}{d}", couleur(CMD, &pad(c, 26))));
    }
    l.push(String::new());
    l.push(format!("  {}", gras("VOTER POUR UN AVENIR")));
    commande(&mut l, "curl -sL -d \"choix=a\" ", &format!("{base}/futur/2031"));
    l.push(String::new());
    film(&mut l, base);
    l.push(String::new());
    l
}

pub fn accueil(memoire: f64, base: &str) -> Vec<String> {
    let mut l = vec![
        String::new(),
        format!("  {}", couleur(GRIS, "> peux-tu voyager dans le temps ?_")),
        format!("  {}", couleur(PORTAIL, "░▒▓█ connexion établie · année 2046 █▓▒░")),
        String::new(),
    ];
    l.extend(banniere());
    l.push(String::new());
    l.push(centre(&format!("{} {}", gras(&couleur(PORTAIL, "Mnémosyne 2046")), couleur(GRIS, "· le musée des souvenirs du futur")), LARGEUR));
    l.push(String::new());
    l.extend(PITCH.iter().map(|p| format!("  {} {}", couleur(PORTAIL, "┃"), couleur(252, p))));
    l.push(String::new());
    l.push(memoire_ligne(memoire));
    l.push(String::new());
    l.extend(commandes(base));
    l
}

pub fn passe(m: &Musee, base: &str) -> Vec<String> {
    let mut l = vec![
        String::new(),
        titre("EXPOSITION PERMANENTE · 2006 → 2026", 214),
        format!("  {}", couleur(GRIS, "Ce qui s'est vraiment passé. Ces souvenirs-là sont nets : ils sont réels.")),
        String::new(),
    ];
    film(&mut l, base);
    l.push(String::new());
    let mut annee_avant = 0;
    for p in &m.passe {
        let c = couleur_aile(p.aile);
        // A year shown once, so two memories of the same year hang off the same mark of the timeline.
        let annee = if p.annee == annee_avant { " ".repeat(4) } else { gras(&p.annee.to_string()) };
        annee_avant = p.annee;
        l.push(format!("  {annee} {} {}  {}", couleur(c, "━━◆"), couleur(c, p.aile.libelle()), gras(&p.titre)));
        for t in wrap(&p.texte, 68) {
            l.push(format!("       {}  {}", couleur(c, "┃"), couleur(250, &t)));
        }
        l.push(format!("       {}", couleur(240, "┃")));
    }
    l.push(portail());
    l.push(String::new());
    // The film's ending, as on the site, which then starts the guided tour at 2031.
    l.push(format!("  {}", couleur(252, "Retour en 2026. Vos souvenirs du futur s'effacent déjà.")));
    l.push(format!("  {}", gras("Le temps presse : à vous de décider lesquels survivront.")));
    commande(&mut l, "curl -sL ", &format!("{base}/futur/2031"));
    l.push(String::new());
    l
}

fn meneur(o: &OptionVue) -> bool {
    o.clarte >= 1.0
}

fn il_y_a(s: u64) -> String {
    match s {
        0..60 => format!("il y a {s} s"),
        60..3600 => format!("il y a {} min", s / 60),
        3600..86400 => format!("il y a {} h", s / 3600),
        _ => format!("il y a {} j", s / 86400),
    }
}

fn ligne_vote(v: &VoteRecent) -> String {
    let (source, c) = match v.source {
        Source::Terminal => ("terminal", CMD),
        Source::Site => ("site web", PORTAIL),
    };
    format!(
        "  {}  {}  {} · {}) {}",
        couleur(GRIS, &pad(&il_y_a(v.il_y_a_s), 14)),
        couleur(c, source),
        v.annee,
        v.lettre,
        tronque(&v.titre, 40)
    )
}

fn rang_option(o: &OptionVue) -> String {
    let meneur = meneur(o);
    let t = pad(&tronque(&o.titre, 40), 40);
    let t = if meneur { gras(&couleur(couleur_aile(o.aile), &t)) } else { couleur(gris_clarte(o.clarte), &t) };
    let etoile = if meneur { couleur(220, " ★") } else { String::new() };
    format!("   {}) {t} {}  {:>3} %{etoile}", o.lettre, couleur(couleur_aile(o.aile), &barre(o.part, 18)), pct(o.part))
}

pub fn futur(v: &FuturVue, base: &str) -> Vec<String> {
    let mut l = vec![
        String::new(),
        titre("EXPOSITION ÉPHÉMÈRE · 2031 → 2046", 45),
        "  Quatre étapes, trois avenirs à chaque fois. Chaque choix est un vote :".to_string(),
        "  les avenirs choisis restent nets, ceux qu'on oublie s'effacent.".to_string(),
        String::new(),
        memoire_ligne(v.memoire_collective),
        String::new(),
        format!("  {}", gras("DERNIERS VOTES")),
    ];
    if v.derniers_votes.is_empty() {
        l.push(format!("  {}", couleur(GRIS, "Aucun vote récent : le vôtre sera le premier.")));
    }
    l.extend(v.derniers_votes.iter().take(5).map(ligne_vote));
    l.push(String::new());
    for (i, e) in v.etapes.iter().enumerate() {
        l.push(format!("  {} {}", gras(&e.annee.to_string()), couleur(240, &format!("· étape {}/{} {}", i + 1, ANNEES_FUTUR.len(), "─".repeat(60)))));
        l.extend(e.options.iter().map(rang_option));
        l.push(String::new());
    }
    l.push(format!("  {}", gras("Voir une étape et voter :")));
    commande(&mut l, "curl -sL ", &format!("{base}/futur/2031"));
    l.push(String::new());
    l
}

pub fn etape(e: &EtapeVue, base: &str) -> Vec<String> {
    let rang = ANNEES_FUTUR.iter().position(|a| *a == e.annee).map_or(0, |i| i + 1);
    let mut l = vec![
        String::new(),
        titre(&format!("{} · VISITE GUIDÉE {rang}/{}", e.annee, ANNEES_FUTUR.len()), 45),
        "  Trois avenirs possibles. Lequel voulez-vous garder en mémoire ?".to_string(),
        String::new(),
    ];
    for o in &e.options {
        let c = couleur_aile(o.aile);
        let etoile = if meneur(o) { couleur(220, " ★") } else { String::new() };
        l.push(format!(
            "  {}) {} {}  {:>3} %{etoile}",
            gras(&o.lettre.to_string()),
            couleur(c, &pad(&format!("◆ {}", o.aile.libelle()), 22)),
            couleur(c, &barre(o.part, 20)),
            pct(o.part)
        ));
        // A rule in the wing's colour down the option, so each of the three reads as its own card.
        let bord = |s: &str| format!("   {} {s}", couleur(c, "┃"));
        l.push(bord(&gras(&couleur(c, &o.titre))));
        let g = if o.clarte >= 1.0 { 252 } else { GRIS };
        l.extend(wrap(&o.texte_efface, 72).iter().map(|t| bord(&couleur(g, t))));
        l.push(bord(&etat_souvenir(o.clarte)));
        if let Some(ch) = &o.chemin {
            let t = if meneur(o) { "LE CHEMIN · ce qu'on peut commencer dès 2026" } else { "VOTRE CHEMIN · ce que vous pouvez commencer dès 2026" };
            l.push(bord(&gras(t)));
            l.extend(ch.iter().enumerate().map(|(k, s)| bord(&format!("  {}. {s}", k + 1))));
        }
        l.push(String::new());
    }
    l.push(format!("  {}", gras("VOTER  (remplacez a par b ou c)")));
    commande(&mut l, "curl -sL -d \"choix=a\" ", &format!("{base}/futur/{}", e.annee));
    match ANNEES_FUTUR.iter().find(|a| **a > e.annee) {
        Some(suivante) => {
            l.push(format!("  {}", couleur(GRIS, "Étape suivante :")));
            commande(&mut l, "curl -sL ", &format!("{base}/futur/{suivante}"));
        }
        None => {
            l.push(format!("  {}", couleur(GRIS, "Le futur choisi par tous :")));
            commande(&mut l, "curl -sL ", &format!("{base}/futur/bilan"));
        }
    }
    l.push(String::new());
    l
}

pub fn vote_ok(avant: &EtapeVue, apres: &EtapeVue, lettre: char, base: &str) -> Vec<String> {
    let mut l = vec![String::new()];
    let a = avant.options.iter().find(|o| o.lettre == lettre);
    if let (Some(a), Some(b)) = (a, apres.options.iter().find(|o| o.lettre == lettre)) {
        l.push(format!("  {} {}", gras(&couleur(120, "✓ Vote enregistré :")), gras(&format!("{}) {}", b.lettre, b.titre))));
        l.push(format!("    {} % → {} %   {}", pct(a.part), pct(b.part), couleur(GRIS, "ce souvenir devient plus net pour tout le monde")));
        l.push(format!("    {}", couleur(GRIS, "Visible aussi sur le site :")));
        l.push(format!("    {}", couleur(CMD, &format!("{base}/futur/{}", apres.annee))));
    }
    l.extend(etape(apres, base));
    l
}

pub fn erreur(titre_erreur: &str, detail: &str, base: &str) -> Vec<String> {
    let mut l = vec![String::new(), format!("  {}", gras(&couleur(203, &format!("✗ {titre_erreur}"))))];
    l.extend(wrap(detail, 74).iter().map(|t| format!("    {t}")));
    l.push(String::new());
    l.extend(commandes(base));
    l
}

pub fn bilan(v: &FuturVue, base: &str) -> Vec<String> {
    let mut l = vec![
        String::new(),
        titre("LE FUTUR QUE LES VISITEURS ONT CHOISI", 170),
        "  À chaque étape, l'avenir le plus choisi. C'est lui qui reste net.".to_string(),
        String::new(),
        memoire_ligne(v.memoire_collective),
        String::new(),
    ];
    for e in &v.etapes {
        let Some(o) = e.options.iter().find(|o| o.chemin.is_some()) else { continue };
        let c = couleur_aile(o.aile);
        l.push(format!(
            "  {} {} {} {} {}",
            gras(&e.annee.to_string()),
            couleur(c, "━━◆"),
            gras(&couleur(c, &pad(&tronque(&o.titre, 40), 40))),
            couleur(c, &barre(o.part, 12)),
            couleur(GRIS, &format!("{:>3} %", pct(o.part)))
        ));
        for (k, s) in o.chemin.iter().flatten().enumerate() {
            l.push(format!("       {}  {}. {s}", couleur(c, "┃"), k + 1));
        }
        l.push(format!("       {}", couleur(240, "┃")));
    }
    l.push(format!("  {}", gras("Pas d'accord ? Changez l'avenir :")));
    commande(&mut l, "curl -sL ", &format!("{base}/futur"));
    l.push(String::new());
    l
}

/// The last door: the greatest achievement of 2046 is a mirror, because people made every other one.
pub fn miroir(base: &str) -> Vec<String> {
    let or = |s: &str| couleur(222, s);
    let mut l = vec![String::new(), titre("LA DERNIÈRE PORTE · SALLE 2046", 222), String::new()];
    for r in [
        "┌───────────────────────────────────────────────┐",
        "│                                               │",
        "│   DÉCOUVREZ LA PLUS GRANDE RÉUSSITE DE 2046   │",
        "│                                               │",
        "│                                          ●    │",
        "│                                               │",
        "└───────────────────────────────────────────────┘",
    ] {
        l.push(centre(&or(r), LARGEUR));
    }
    l.push(String::new());
    l.push(centre(&couleur(GRIS, "La porte s'ouvre. Pas de machine derrière : un miroir."), LARGEUR));
    l.push(String::new());
    let glace = [".-\"\"\"\"\"\"\"\"\"\"-.", ".'              '.", "/                  \\", "|       Vous.        |", "\\                  /", "'.              .'", "'-..........-'"];
    // Pale cyan at the rims to white at the centre: the glass catches the light where the visitor stands.
    for (r, c) in glace.iter().zip([195, 159, 153, 255, 153, 159, 195]) {
        l.push(centre(&gras(&couleur(c, r)), LARGEUR));
    }
    l.push(String::new());
    l.push(centre(&couleur(GRIS, "2046 · L'être humain · Inv. 2046-Vous"), LARGEUR));
    l.push(String::new());
    let pourquoi = "Pourquoi un miroir ? Parce que ce sont des humains qui ont inventé ces technologies, \
                    surmonté les catastrophes et reconstruit le monde, grâce à leur intelligence et à leur solidarité.";
    l.extend(wrap(pourquoi, 74).iter().map(|t| format!("  {t}")));
    l.push(String::new());
    l.push(format!("  {}", gras(&couleur(203, "Nous sommes en 2026. Le temps presse."))));
    l.push("  Ce futur ne se construira pas sans vous.".to_string());
    l.push(format!("  {}", gras("La technologie est un outil. L'acteur du changement, c'est vous.")));
    l.push(String::new());
    l.push(format!("  {}", gras("Vos premiers pas, dès aujourd'hui :")));
    commande(&mut l, "curl -sL ", &format!("{base}/futur/bilan"));
    l.push(String::new());
    l
}

pub fn musee(m: &Musee, v: &FuturVue) -> Vec<String> {
    const COL: usize = 22;
    let ailes = [Aile::Innovation, Aile::Decouverte, Aile::Aventure];
    // One year over as many lines as its tallest cell, then a blank line: titles wrap instead of being cut.
    let rangee = |l: &mut Vec<String>, annee: u16, cellules: [Vec<String>; 3]| {
        for k in 0..cellules.iter().map(Vec::len).max().unwrap_or(0) {
            let a = if k == 0 { gras(&annee.to_string()) } else { " ".repeat(4) };
            let c: Vec<String> = cellules.iter().map(|c| pad(c.get(k).map_or("", String::as_str), COL)).collect();
            l.push(format!("  {a}   {}", c.join("  ")));
        }
        l.push(String::new());
    };
    let mut l = vec![
        String::new(),
        titre("LE COULOIR DU MUSÉE · 2006 → 2046", 250),
        "  Trois salles thématiques. En haut l'exposition permanente, en bas l'éphémère.".to_string(),
        String::new(),
    ];
    l.push(format!("  {}  {}", gras("ANNÉE"), ailes.map(|a| gras(&couleur(couleur_aile(a), &pad(a.libelle(), COL)))).join("  ")));
    l.push(format!("  {}", couleur(240, &format!("{}  {}", "─".repeat(5), ["─".repeat(COL), "─".repeat(COL), "─".repeat(COL)].join("  ")))));
    let mut par_annee: BTreeMap<u16, [Vec<String>; 3]> = BTreeMap::new();
    for p in &m.passe {
        let i = ailes.iter().position(|a| *a == p.aile).unwrap_or(0);
        let cellule = &mut par_annee.entry(p.annee).or_default()[i];
        for (k, t) in wrap(&p.titre, COL - 2).iter().enumerate() {
            cellule.push(couleur(couleur_aile(p.aile), &format!("{} {t}", if k == 0 { "◆" } else { " " })));
        }
    }
    for (annee, mut cellules) in par_annee {
        cellules.iter_mut().filter(|c| c.is_empty()).for_each(|c| c.push(couleur(238, "·")));
        rangee(&mut l, annee, cellules);
    }
    l.push(portail());
    l.push(String::new());
    for e in &v.etapes {
        // Titles padded to the same height so the three bars of a year sit on one line.
        let n = e.options.iter().map(|o| wrap(&o.titre, COL).len()).max().unwrap_or(0);
        let cellules = [0, 1, 2].map(|i| {
            let Some(o) = e.options.get(i) else { return Vec::new() };
            let c = couleur_aile(o.aile);
            let mut cel: Vec<String> = wrap(&o.titre, COL)
                .iter()
                .map(|t| if o.chemin.is_some() { gras(&couleur(c, t)) } else { couleur(gris_clarte(o.clarte), t) })
                .collect();
            cel.resize(n, String::new());
            cel.push(format!("{} {}", couleur(c, &barre(o.part, COL - 6)), couleur(GRIS, &format!("{:>3} %", pct(o.part)))));
            cel
        });
        rangee(&mut l, e.annee, cellules);
    }
    l.push(format!("  {}", couleur(GRIS, "Plus un avenir est choisi, plus il reste net. % = votes des visiteurs.")));
    l.push(String::new());
    l
}

/// A museum label: the wing's drawing on the left, the title and text beside it (60 columns).
fn cartel(a: Aile, titre_colore: String, texte: &str, gris: u8) -> Vec<String> {
    let dessin = art(a);
    let mut droite = vec![titre_colore, String::new()];
    droite.extend(wrap(texte, 60).iter().map(|t| couleur(gris, t)));
    (0..droite.len().max(dessin.len()))
        .map(|k| {
            let gauche = dessin.get(k).map_or(String::new(), |d| couleur(couleur_aile(a), d));
            format!("  {}{}", pad(&gauche, 16), droite.get(k).map_or("", String::as_str))
        })
        .collect()
}

pub fn expo_passe(p: &Passe) -> Vec<String> {
    let c = couleur_aile(p.aile);
    let mut l = vec![String::new(), titre(&format!("SOUVENIR · {} · {}", p.annee, p.aile.libelle()), c), String::new()];
    l.extend(cartel(p.aile, gras(&p.titre), &p.texte, 252));
    l.push(String::new());
    l.push(format!("  {}", couleur(120, "✓ Souvenir réel : celui-là ne s'efface pas.")));
    l.push(String::new());
    l
}

pub fn expo_futur(o: &OptionVue, base: &str) -> Vec<String> {
    let c = couleur_aile(o.aile);
    let mut l = vec![String::new(), titre(&format!("SOUVENIR DU FUTUR · {} · {}", o.annee, o.aile.libelle()), c), String::new()];
    l.extend(cartel(o.aile, gras(&couleur(c, &o.titre)), &o.texte_efface, if o.clarte >= 1.0 { 252 } else { GRIS }));
    l.push(String::new());
    l.push(format!("  Mémoire du souvenir  {}  {} %", couleur(c, &barre(o.clarte, 20)), pct(o.clarte)));
    l.push(format!("  {}", etat_souvenir(o.clarte)));
    if let Some(ch) = &o.chemin {
        l.push(String::new());
        l.push(format!("  {}", gras("LE CHEMIN · ce qu'on peut commencer dès 2026")));
        l.extend(ch.iter().enumerate().map(|(k, s)| format!("    {}. {s}", k + 1)));
    }
    l.push(String::new());
    l.push(format!("  {}", gras("Vous vous en souvenez ? Votez pour lui :")));
    commande(&mut l, &format!("curl -sL -d \"choix={}\" ", o.lettre), &format!("{base}/futur/{}", o.annee));
    l.push(String::new());
    l
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal::strip_ansi;
    use crate::votes::{Source, VoteStore};
    use std::path::Path;

    const BASE: &str = "https://mnemosyne-2046-production.up.railway.app";

    fn verifie(lignes: &[String]) {
        assert!(!lignes.is_empty());
        for l in lignes {
            let p = strip_ansi(l);
            assert!(largeur(l) <= 80, "trop large ({}) : {p}", largeur(l));
            assert!(!p.contains('\r') && !p.contains('\n'), "{p}");
            let b = p.as_bytes();
            for i in 1..b.len() {
                assert!(!(b[i - 1] == b'<' && b[i].is_ascii_alphabetic()), "balise HTML ? {p}");
            }
        }
    }

    fn ctx(nom: &str) -> (Musee, VoteStore) {
        let m = Musee::charger(Path::new("data/musee.json")).unwrap();
        let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let v = VoteStore::ouvrir(std::env::temp_dir().join(format!("mnemo-ecrans-{nom}-{n}/votes.json")));
        (m, v)
    }

    fn texte(lignes: &[String]) -> String {
        // The ┃ rule is decoration, not text: drop it so sentences wrapped beside it read whole.
        lignes.iter().map(|l| strip_ansi(l).trim().trim_start_matches('┃').trim().to_string()).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn musee_et_futur_sans_titre_coupe() {
        let (m, v) = ctx("coupe");
        let f = v.vue_futur(&m);
        for lignes in [musee(&m, &f), futur(&f, BASE), commandes(BASE)] {
            let t = texte(&lignes);
            assert!(!t.contains('…'), "titre coupé : {t}");
        }
        let t = texte(&commandes(BASE));
        assert!(!t.contains("2036Un"), "commande collée à sa description : {t}");
    }

    #[test]
    fn tous_les_ecrans_80_colonnes() {
        let (m, v) = ctx("80");
        let f = v.vue_futur(&m);
        verifie(&accueil(f.memoire_collective, BASE));
        verifie(&commandes(BASE));
        verifie(&passe(&m, BASE));
        verifie(&futur(&f, BASE));
        verifie(&bilan(&f, BASE));
        verifie(&musee(&m, &f));
        verifie(&miroir(BASE));
        verifie(&erreur("Ce souvenir n'existe pas (encore).", "Essayez une des commandes ci-dessous.", BASE));
        for e in &f.etapes {
            verifie(&etape(e, BASE));
            verifie(&vote_ok(e, e, 'b', BASE));
            for o in &e.options {
                verifie(&expo_futur(o, BASE));
            }
        }
        for p in &m.passe {
            verifie(&expo_passe(p));
        }
    }

    #[test]
    fn accueil_contenu() {
        let t = texte(&accueil(0.41, BASE));
        for attendu in [
            "De retour de 2046, on a rapporté les réussites de l'Humanité.",
            "Mais ces souvenirs du futur s'effacent : seuls ceux qu'on choisit restent.",
            "Un musée ouvert à toutes et tous, même sans navigateur.",
            "Mnémosyne 2046",
            "/futur",
            "choix=a",
            "41 %",
        ] {
            assert!(t.contains(attendu), "manque « {attendu} » dans : {t}");
        }
    }

    #[test]
    fn miroir_contenu() {
        let t = texte(&miroir(BASE));
        for attendu in [
            "DÉCOUVREZ LA PLUS GRANDE RÉUSSITE DE 2046",
            "Vous.",
            "Nous sommes en 2026. Le temps presse.",
            "La technologie est un outil",
            "/futur/bilan",
        ] {
            assert!(t.contains(attendu), "manque « {attendu} » dans : {t}");
        }
    }

    #[test]
    fn etape_texte_efface_identique_api() {
        let (m, v) = ctx("efface");
        for e in v.vue_futur(&m).etapes {
            let t = texte(&etape(&e, BASE));
            for o in &e.options {
                let attendu = o.texte_efface.split_whitespace().collect::<Vec<_>>().join(" ");
                assert!(t.contains(&attendu), "texte_efface absent pour {}", o.id);
            }
        }
    }

    #[test]
    fn voyage_finit_net_en_3s() {
        let f = voyage(BASE);
        assert!(f.iter().map(|(ms, _)| ms).sum::<u64>() <= 3000);
        let tout = strip_ansi(&f.iter().map(|(_, s)| s.as_str()).collect::<String>());
        for rang in banniere_brute() {
            assert!(tout.contains(&rang), "bannière finale incomplète : {rang}");
        }
        for l in tout.split(['\n', '\r']) {
            assert!(largeur(l) <= 80, "trop large : {l}");
        }
        assert!(tout.contains("/futur"));
    }

    #[test]
    fn vote_ok_montre_avant_apres() {
        let (m, v) = ctx("voteok");
        let e = v.vue_etape(&m, 2031).unwrap();
        let t = texte(&vote_ok(&e, &e, 'a', BASE));
        assert!(t.contains("Vote enregistré") && t.contains('→'), "{t}");
    }

    #[test]
    fn futur_montre_les_derniers_votes() {
        let (m, v) = ctx("journal");
        v.voter(&m, 2046, 'b', "1.2.3.4".parse().unwrap(), Source::Terminal).unwrap();
        let lignes = futur(&v.vue_futur(&m), BASE);
        verifie(&lignes);
        let t = texte(&lignes);
        assert!(t.contains("DERNIERS VOTES") && t.contains("terminal") && t.contains("La thérapie génique qui guérit tout"), "{t}");
    }

    #[test]
    fn vote_minoritaire_revele_votre_chemin_sans_etoile() {
        let (m, v) = ctx("revele");
        v.definir("apprendre-en-ligne-2031", 50);
        v.definir("secret-memoire-2031", 10);
        v.definir("ecole-du-monde-2031", 5);
        let avant = v.vue_etape(&m, 2031).unwrap();
        let apres = v.vue_apres_vote(&m, 2031, 'c').unwrap();
        let lignes = vote_ok(&avant, &apres, 'c', BASE);
        verifie(&lignes);
        let t = texte(&lignes);
        assert!(t.contains("VOTRE CHEMIN"), "{t}");
        assert!(t.contains(&m.option("ecole-du-monde-2031").unwrap().1.chemin[0]), "{t}");
        assert_eq!(t.matches('★').count(), 1, "seul le meneur a l'étoile : {t}");
    }
}
