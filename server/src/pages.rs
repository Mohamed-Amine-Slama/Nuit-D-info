// Rendu HTML côté serveur (SSR), en français ou en anglais. Le contenu de chaque page est injecté dans
// <main> de web/index.html, avec les mêmes classes CSS que l'app monopage. Sans JavaScript, le musée
// reste complet et on peut voter par formulaire ; avec JavaScript, l'app reprend la main.
use crate::model::{FutureOption, Lang, Past, Step};
use crate::App;
use axum::http::StatusCode;
use std::fmt::Write;

pub enum Page {
    Entree,
    Passe,
    Futur,
    Bilan,
    Etape(i32, Option<String>),
    Musee,
    Expo(String),
    NotFound,
    Erreur(i32, String),
}

pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

pub fn wing_label(aile: &str, l: Lang) -> &'static str {
    match aile {
        "innovation" => "Innovation",
        "decouverte" => l.t("Découverte", "Discovery"),
        "aventure" => l.t("Aventure", "Adventure"),
        _ => "",
    }
}
fn icon(aile: &str) -> &'static str {
    match aile {
        "decouverte" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><circle cx="12" cy="12" r="4.5"/><ellipse cx="12" cy="12" rx="10.5" ry="3.6" transform="rotate(-22 12 12)"/></svg>"#,
        "aventure" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" aria-hidden="true"><path d="M2 20 9 7l4 7 2.5-3.5L22 20z"/><path d="M9 7V3l3 1.5L9 6"/></svg>"#,
        _ => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" aria-hidden="true"><path d="M13 2 4 14h7l-1 8 9-12h-7l1-8z"/></svg>"#,
    }
}
fn wing_tag(aile: &str, l: Lang) -> String {
    format!(r#"<span class="wing" data-aile="{}">{}{}</span>"#, esc(aile), icon(aile), wing_label(aile, l))
}
pub fn pct(x: f64) -> i64 {
    (x * 100.0).round() as i64
}
pub fn fade_label(clarte: f64, l: Lang) -> String {
    if clarte >= 1.0 {
        l.t("Souvenir net.", "Clear memory.").into()
    } else {
        format!("{} {} %.", l.t("Souvenir effacé à", "Memory faded by"), 100 - pct(clarte))
    }
}
/// « 1 vote » / « 31 votes » : identique en français et en anglais.
pub fn votes_label(n: u64, _l: Lang) -> String {
    format!("{n} vote{}", if n > 1 { "s" } else { "" })
}
pub fn leader(s: &Step) -> &FutureOption {
    s.options.iter().find(|o| o.chemin.is_some()).unwrap_or(&s.options[0])
}
fn chemin_block(c: &Option<Vec<String>>, titre: &str, l: Lang) -> String {
    match c {
        Some(v) if !v.is_empty() => {
            let li: String = v.iter().map(|x| format!("<li>{}</li>", esc(x))).collect();
            format!(
                r#"<section class="chemin" aria-label="{}"><h3>{}</h3><ol>{li}</ol></section>"#,
                l.t("Le chemin : ce qu’on peut commencer dès 2026", "The path: what we can start doing in 2026"),
                esc(titre)
            )
        }
        _ => String::new(),
    }
}
const YEARS: [i32; 5] = [2030, 2034, 2038, 2042, 2046];
const LANES: [&str; 3] = ["innovation", "decouverte", "aventure"];

pub fn render(app: &App, p: &Page, l: Lang) -> (StatusCode, String) {
    let futur = app.futur(l);
    let (status, title, era, nav, body) = match p {
        Page::Entree => (StatusCode::OK, l.t("Entrée", "Entrance").to_string(), "entree", "", entree(l)),
        Page::Passe => (StatusCode::OK, l.t("Le passé", "The past").into(), "passe", "passe", passe(&app.passe(l), l)),
        Page::Futur => (StatusCode::OK, l.t("Écrire le futur", "Write the future").into(), "futur", "futur", futur_page(&futur, l)),
        Page::Bilan => (StatusCode::OK, l.t("Mon 2046", "My 2046").into(), "futur", "futur", bilan(&futur, l)),
        Page::Etape(a, v) => {
            let step = futur.etapes.iter().find(|s| s.annee == *a).expect("étape vérifiée");
            (StatusCode::OK, format!("{a} · {}", l.t("Écrire le futur", "Write the future")), "futur", "futur", etape(step, v.as_deref(), None, l))
        }
        Page::Erreur(a, msg) => match futur.etapes.iter().find(|s| s.annee == *a) {
            Some(step) => (StatusCode::OK, format!("{a} · {}", l.t("Écrire le futur", "Write the future")), "futur", "futur", etape(step, None, Some(msg), l)),
            None => not_found(l),
        },
        Page::Musee => (StatusCode::OK, l.t("Le musée", "The museum").into(), "musee", "musee", musee(&app.passe(l), &futur.etapes, l)),
        Page::Expo(id) => match app.musee.expo(id, &app.votes(), l) {
            Some(crate::model::Expo::Past(e)) => (StatusCode::OK, e.titre.clone(), "musee", "musee", expo_past(&e, l)),
            Some(crate::model::Expo::Future(o)) => (StatusCode::OK, o.titre.clone(), "musee", "musee", expo_future(&o, l)),
            None => not_found(l),
        },
        Page::NotFound => not_found(l),
    };
    (status, shell(app, &title, era, nav, p, futur.memoire_collective, &body, l))
}

fn not_found(l: Lang) -> (StatusCode, String, &'static str, &'static str, String) {
    (
        StatusCode::NOT_FOUND,
        l.t("Introuvable", "Not found").into(),
        "futur",
        "",
        format!(
            r#"<section class="page"><div class="page-head"><p class="kicker">{}</p><h1>{}</h1>
<p class="lede">{}</p></div><div class="btn-row"><a class="btn btn-primary" href="/musee">{}</a></div></section>"#,
            l.t("Erreur 404", "Error 404"),
            l.t("Ce souvenir n’existe pas.", "This memory does not exist."),
            l.t("Ni dans le passé, ni dans les futurs possibles.", "Not in the past, nor in any possible future."),
            l.t("Retour au musée", "Back to the museum")
        ),
    )
}

/// Textes fixes de web/index.html à traduire quand la page est rendue en anglais.
const SHELL_EN: &[(&str, &str)] = &[
    ("<html lang=\"fr\">", "<html lang=\"en\">"),
    ("Le musée des réussites de l’Humanité, 2006 → 2046. Les souvenirs du futur s’effacent. Votre choix les fait vivre.",
     "The museum of Humanity’s achievements, 2006 → 2046. Memories of the future are fading. Your choice keeps them alive."),
    (">Aller au contenu<", ">Skip to content<"),
    ("Mnémosyne 2046, accueil", "Mnémosyne 2046, home"),
    ("Parcours du musée", "Museum journey"),
    (">Le Passé<", ">The Past<"),
    (">Le Futur<", ">The Future<"),
    (">Le Musée<", ">The Museum<"),
    (">MÉMOIRE COLLECTIVE<", ">COLLECTIVE MEMORY<"),
    ("Données de démonstration · serveur indisponible", "Demo data · server unavailable"),
    ("Ce musée a besoin de JavaScript. Sa version texte reste accessible avec <code>curl</code>.",
     "This museum works best with JavaScript. A text version is available with <code>curl</code>."),
];

/// Injecte la page dans web/index.html (relu à chaque requête : on peut éditer le front sans redémarrer).
#[allow(clippy::too_many_arguments)]
fn shell(app: &App, title: &str, era: &str, nav: &str, p: &Page, mem: f64, body: &str, l: Lang) -> String {
    let tpl = std::fs::read_to_string(app.web_dir.join("index.html")).unwrap_or_else(|_| {
        "<!doctype html><html lang=\"fr\"><head><meta charset=\"utf-8\"><title>Mnémosyne 2046</title></head><body><main id=\"main\" tabindex=\"-1\"></main></body></html>".into()
    });
    let m = pct(mem);
    let route = match p { Page::NotFound => "404", _ => era };
    let mut out = tpl
        .replacen(
            "<title>Mnémosyne 2046 · le musée des souvenirs du futur</title>",
            &format!("<title>{} · Mnémosyne 2046</title>", esc(title)),
            1,
        )
        .replacen("<body>", &format!(r#"<body data-era="{era}" data-route="{route}" style="--mem:{mem:.3}">"#), 1)
        .replacen(r#"<span class="memory-value">— %</span>"#, &format!(r#"<span class="memory-value">{m} %</span>"#), 1)
        .replacen(
            "Mémoire collective : chargement. Voir mon 2046.",
            &format!("{} : {m} %. {}", l.t("Mémoire collective", "Collective memory"), l.t("Voir mon 2046.", "See my 2046.")),
            1,
        )
        .replacen(r#"<main id="main" tabindex="-1"></main>"#, &format!(r#"<main id="main" tabindex="-1" data-ssr>{body}</main>"#), 1);
    if l == Lang::En {
        for (fr, en) in SHELL_EN {
            out = out.replacen(fr, en, 1);
        }
    }
    if !nav.is_empty() {
        out = out.replacen(&format!(r#"data-nav="{nav}""#), &format!(r#"data-nav="{nav}" aria-current="page""#), 1);
    }
    out
}

// ------------------------------------------------------------------ Pages
fn entree(l: Lang) -> String {
    // Le champ n'a pas de name : rien de ce qui est tapé n'est envoyé, même sans JavaScript.
    format!(
        r#"<section class="entree"><div class="entree-inner">
<h1 data-scramble>{h1}<span>{h2}</span></h1>
<p class="tagline">{tag}</p>
<form class="holo panel" action="/passe" method="get" data-form>
<div class="holo-top"><span>{ai}</span><span>n° 2046</span></div>
<label class="prompt"><span aria-hidden="true">&gt;</span><span class="sr-only">{sr}</span>
<input type="text" autocomplete="off" spellcheck="false" maxlength="200" placeholder="{ph}" data-input></label>
<div class="holo-log" aria-live="polite" data-log></div>
<div class="holo-foot"><p>{priv}</p><button class="btn btn-primary" type="submit">{go}</button></div>
</form>
<a class="secondary" href="/musee">{skip}</a>
</div></section>"#,
        h1 = l.t("Nous avons vu 2046.", "We have seen 2046."),
        h2 = l.t("Les souvenirs s’effacent déjà.", "The memories are already fading."),
        tag = l.t(
            "Un musée qui ne garde que ce que vous choisissez.",
            "A museum that only keeps what you choose."
        ),
        ai = l.t("Registre des visiteurs", "Visitors’ register"),
        sr = l.t(
            "Écrivez un mot puis Entrée (rien n’est envoyé)",
            "Write a word then Enter (nothing is sent)"
        ),
        ph = l.t("Votre nom, un mot…", "Your name, a word…"),
        priv = l.t("Rien n’est envoyé.", "Nothing is sent."),
        go = l.t("Entrer", "Enter"),
        skip = l.t("Aller au musée", "Go to the museum"),
    )
}

/// Photo d'une exposition (même balisage que photo() côté JS) : tirage d'archive ou tirage qui pâlit.
fn photo(src: &str, clarte: Option<f64>, cls: &str) -> String {
    match clarte {
        Some(c) => format!(r#"<figure class="photo {cls} fading" style="--clarte:{c}"><img src="{s}" alt="" loading="lazy" decoding="async" width="1200" height="800"></figure>"#, s = esc(src)),
        None => format!(r#"<figure class="photo {cls} print"><img src="{s}" alt="" loading="lazy" decoding="async" width="1200" height="800"></figure>"#, s = esc(src)),
    }
}

fn past_card(p: &Past, l: Lang) -> String {
    let glyph = match &p.image {
        Some(src) => format!(r#"<img src="{}" alt="">"#, esc(src)),
        None => icon(&p.aile).into(),
    };
    format!(
        r#"<li class="expo-card panel past" data-aile="{a}"><div class="glyph">{glyph}</div><span class="y">{y}</span>{w}<h2>{t}</h2><p>{x}</p><a href="/expo/{id}">{see}<span class="sr-only"> : {t}</span></a></li>"#,
        a = esc(&p.aile), y = p.annee, w = wing_tag(&p.aile, l), t = esc(&p.titre), x = esc(&p.texte), id = esc(&p.id),
        see = l.t("Voir l’exposition", "View the exhibit")
    )
}

fn passe(items: &[Past], l: Lang) -> String {
    let cards: String = items.iter().map(|p| past_card(p, l)).collect();
    format!(
        r#"<section class="page"><div class="page-head"><p class="kicker gold">{k}</p><h1 data-scramble>{h}</h1>
<p class="lede">{lede}</p></div>
<ol class="passe-list">{cards}</ol>
<div class="c-portal" role="separator"><div class="bar"></div><p class="lbl">{today}</p></div>
<div class="btn-row"><a class="btn btn-primary" href="/futur">{next}</a><a class="btn btn-ghost" href="/musee">{mus}</a></div></section>"#,
        k = l.t("Le passé", "The past"),
        h = l.t("Vingt ans de réussites.", "Twenty years of achievements."),
        lede = l.t(
            "Douze souvenirs, avant 2026.",
            "Twelve memories, before 2026."
        ),
        today = l.t("2026 · AUJOURD’HUI", "2026 · TODAY"),
        next = l.t("Imaginer la suite", "Imagine what comes next"),
        mus = l.t("Le musée", "The museum"),
    )
}

fn memory_big(m: f64, l: Lang) -> String {
    format!(
        r#"<div class="memory-big" style="--mem:{m};margin-bottom:34px"><svg viewBox="0 0 40 40" aria-hidden="true"><circle class="track" cx="20" cy="20" r="16"></circle><circle class="value" cx="20" cy="20" r="16" pathLength="100"></circle></svg>
<p><b>{p} %</b><span class="muted">{txt}</span></p></div>"#,
        p = pct(m),
        txt = l.t("de mémoire encore nette", "of memory still clear")
    )
}

fn futur_page(f: &crate::model::Futur, l: Lang) -> String {
    let mut ms = String::new();
    for s in &f.etapes {
        let _ = write!(
            ms,
            r#"<li style="list-style:none"><a class="milestone panel" href="/futur/{y}"><span class="y">{y}</span><span class="s">{todo}</span><span class="t"><span class="muted">{lead}</span> {t}</span></a></li>"#,
            y = s.annee, t = esc(&leader(s).titre), todo = l.t("À écrire", "To write"), lead = l.t("En tête :", "Leading:")
        );
    }
    format!(
        r#"<section class="page"><div class="page-head"><h1 data-scramble>{h}</h1>
<p class="lede">{lede}</p></div>
{mem}<ol class="milestones" aria-label="{steps}">{ms}</ol>
<div class="btn-row"><a class="btn btn-primary" href="/futur/2030">{start}</a><a class="btn btn-ghost" href="/musee">{mus}</a></div></section>"#,
        h = l.t("Cinq souvenirs à sauver.", "Five memories to save."),
        lede = l.t(
            "Un vote par année. Le plus choisi reste lisible.",
            "One vote per year. The most chosen stays readable."
        ),
        mem = memory_big(f.memoire_collective, l),
        steps = l.t("Les cinq étapes", "The five steps"),
        start = l.t("Commencer en 2030", "Start in 2030"),
        mus = l.t("Parcourir le musée", "Explore the museum"),
    )
}

fn etape(step: &Step, mine: Option<&str>, error: Option<&str>, l: Lang) -> String {
    let a = step.annee;
    let idx = YEARS.iter().position(|&y| y == a).unwrap_or(0);
    let next = YEARS.get(idx + 1);
    let nav: String = YEARS
        .iter()
        .map(|y| format!(r#"<li><a href="/futur/{y}"{}>{y}</a></li>"#, if *y == a { r#" aria-current="step""# } else { "" }))
        .collect();
    let mut cards = String::new();
    for o in &step.options {
        let lead = o.chemin.is_some();
        let is_mine = mine == Some(o.lettre.as_str());
        let bottom = if mine.is_some() {
            format!(
                r#"<div class="results"><div class="results-line"><span class="results-pct" data-count="{p}">{p} %</span><span class="results-meta">{n}{me}</span></div>
<div class="meter" role="img" aria-label="{p} % {ofv}"><span style="--v:{part}"></span></div>{badge}</div>{chemin}"#,
                p = pct(o.part), n = votes_label(o.votes, l), part = o.part, ofv = l.t("des votes", "of votes"),
                me = if is_mine { l.t(" · votre choix", " · your choice") } else { "" },
                badge = if lead {
                    format!(r#"<span class="badge">{}</span>"#, l.t("En tête · souvenir net", "Leading · clear memory"))
                } else {
                    format!(r#"<span class="results-meta">{} {} %</span>"#, l.t("Netteté", "Clarity"), pct(o.clarte))
                },
                chemin = if lead { chemin_block(&o.chemin, l.t("LE CHEMIN · DÈS 2026", "THE PATH · STARTING 2026"), l) } else { String::new() }
            )
        } else {
            format!(
                r#"<form method="post" action="/futur/{a}"><button class="btn btn-ghost vote-btn" type="submit" name="choix" value="{lt}" data-vote="{lt}">{choose}<span class="sr-only"> : {t}</span></button></form>"#,
                lt = esc(&o.lettre), t = esc(&o.titre), choose = l.t("Choisir ce futur", "Choose this future")
            )
        };
        let _ = write!(
            cards,
            r#"<article class="holo-card{mc}{lc}" data-aile="{aile}" data-lettre="{lt}" style="--clarte:{c}" aria-labelledby="t-{id}">
<div class="card-top">{w}<span class="card-letter">Inv. {a}-{up}</span></div>{ph}<h2 id="t-{id}">{t}</h2>
<p class="efface">{x}</p><span class="sr-only">{fade}</span>{bottom}<a class="results-meta" href="/expo/{id}">{see}</a></article>"#,
            mc = if is_mine { " mine" } else { "" },
            lc = if mine.is_some() && lead { " lead" } else { "" },
            aile = esc(&o.aile), lt = esc(&o.lettre), c = o.clarte, id = esc(&o.id), w = wing_tag(&o.aile, l),
            up = esc(&o.lettre.to_uppercase()), t = esc(&o.titre), x = esc(&o.texte_efface), fade = fade_label(o.clarte, l),
            see = l.t("Voir l’exposition", "View the exhibit"), ph = photo(&format!("/img/{}.webp", o.id), Some(o.clarte), "card-photo")
        );
    }
    let lead = leader(step);
    let foot_btn = match (mine, next) {
        (Some(_), Some(n)) => format!(r#"<a class="btn btn-primary" href="/futur/{n}" data-next>{} {n}</a>"#, l.t("Continuer vers", "Continue to")),
        (Some(_), None) => format!(r#"<a class="btn btn-primary" href="/futur/bilan" data-next>{}</a>"#, l.t("Voir le 2046 collectif", "See our collective 2046")),
        (None, _) => format!(r#"<a class="btn btn-ghost" href="/futur">{}</a>"#, l.t("Toutes les étapes", "All steps")),
    };
    let err = match error {
        Some(m) => format!(r#"<p class="notice" role="alert">{}</p>"#, esc(m)),
        None => String::new(),
    };
    format!(
        r#"<section class="page"><nav aria-label="{navl}"><ol class="steps">{nav}<li><a href="/futur/bilan" class="bilan">{my}</a></li></ol></nav>
<header class="chamber-head"><p class="kicker">{n} / 5</p><h1 class="big-year" data-text="{a}"><span class="sr-only">{year} </span>{a}</h1>
<p class="lede">{lede}</p></header>{err}<div class="cards">{cards}</div>
<footer class="chamber-foot"><p>{foot}</p><div class="btn-row">{foot_btn}</div></footer></section>"#,
        navl = l.t("Étapes du futur", "Steps of the future"),
        my = l.t("Mon 2046", "My 2046"),
        year = l.t("Année", "Year"),
        n = idx + 1,
        lede = if mine.is_some() {
            l.t(
                "Le plus choisi reste lisible. Les autres s’effacent.",
                "The most chosen stays readable. The others fade."
            )
        } else {
            l.t(
                "Laquelle doit rester lisible ?",
                "Which one should stay readable?"
            )
        },
        foot = if mine.is_some() {
            format!("{} {a}, {} <strong>{}</strong>.", l.t("En", "In"), l.t("le futur le plus net est", "the clearest future is"), esc(&lead.titre))
        } else {
            String::new()
        }
    )
}

fn bilan(f: &crate::model::Futur, l: Lang) -> String {
    // Le serveur ne connaît pas les choix du visiteur (localStorage) : il rend le futur collectif ;
    // l'app monopage ajoute « Mon futur » à côté.
    let mut rows = String::new();
    for s in &f.etapes {
        let o = leader(s);
        let _ = write!(
            rows,
            r#"<div class="bilan-row" role="group" aria-label="{y}"><div class="bilan-card panel" style="opacity:.7"><p class="kicker">{y}</p><h3>{js}</h3><a class="btn btn-ghost" href="/futur/{y}">{vote} {y}</a></div>
<div class="bilan-node"><span>{y}</span></div>
<div class="bilan-card panel" data-aile="{a}">{w}<h3><a href="/expo/{id}" style="color:inherit">{t}</a></h3><p class="results-meta">{leadw} {p} % {ofv}</p>
<details><summary>{path}</summary>{ch}</details></div></div>"#,
            y = s.annee, a = esc(&o.aile), w = wing_tag(&o.aile, l), id = esc(&o.id), t = esc(&o.titre), p = pct(o.part),
            js = l.t("Votre choix s’affiche avec JavaScript.", "Your choice appears with JavaScript."),
            vote = l.t("Voter en", "Vote in"),
            leadw = l.t("En tête avec", "Leading with"),
            ofv = l.t("des votes", "of votes"),
            path = l.t("Le chemin, dès 2026", "The path, starting 2026"),
            ch = chemin_block(&o.chemin, l.t("LE CHEMIN", "THE PATH"), l)
        );
    }
    format!(
        r#"<section class="page"><div class="page-head"><h1 data-scramble>{h}</h1>
<p class="lede">{lede}</p></div>
<div class="btn-row" style="margin-bottom:34px"><p class="bilan-score">{m} %<small>{memw}</small></p></div>
<div class="bilan-cols"><p class="bilan-colhead mine">{mine}</p><span aria-hidden="true"></span><p class="bilan-colhead ours">{ours}</p>{rows}</div></section>"#,
        h = l.t("Le futur que nous gardons net.", "The future we keep clear."),
        lede = l.t("Vos choix à gauche, ceux de tous à droite.", "Your choices on the left, everyone’s on the right."),
        m = pct(f.memoire_collective),
        memw = l.t("de mémoire nette", "of memory still clear"),
        mine = l.t("MON FUTUR", "MY FUTURE"),
        ours = l.t("NOTRE FUTUR", "OUR FUTURE"),
    )
}

fn musee(passe: &[Past], etapes: &[Step], l: Lang) -> String {
    use std::collections::BTreeMap;
    // annee → (passé ?, 3 couloirs)
    let mut rows: BTreeMap<i32, (bool, [Option<String>; 3])> = BTreeMap::new();
    for p in passe {
        let i = LANES.iter().position(|x| *x == p.aile).unwrap_or(0);
        let r = rows.entry(p.annee).or_insert((true, Default::default()));
        if r.1[i].is_none() {
            r.1[i] = Some(format!(
                r#"<a class="c-card panel past" data-aile="{a}" href="/expo/{id}">{ph}{w}<h3>{t}</h3></a>"#,
                a = esc(&p.aile), id = esc(&p.id), w = wing_tag(&p.aile, l), t = esc(&p.titre),
                ph = photo(p.image.as_deref().unwrap_or(&format!("/img/{}.webp", p.id)), None, "thumb")
            ));
        }
    }
    for s in etapes {
        for o in &s.options {
            let i = LANES.iter().position(|x| *x == o.aile).unwrap_or(0);
            let r = rows.entry(s.annee).or_insert((false, Default::default()));
            r.1[i] = Some(format!(
                r#"<a class="c-card panel{lead}" data-aile="{a}" href="/expo/{id}" style="--clarte:{c}">{ph}{w}<h3>{t}</h3><p class="efface fade-fx">{x}</p><span class="sr-only">{fade}</span>
<span class="stat">{p} % {ofv} · {cl} {pc} %</span><div class="meter" aria-hidden="true"><span style="--v:{c}"></span></div></a>"#,
                lead = if o.chemin.is_some() { " lead" } else { "" },
                a = esc(&o.aile), id = esc(&o.id), c = o.clarte, w = wing_tag(&o.aile, l), t = esc(&o.titre),
                x = esc(&o.texte_efface), fade = fade_label(o.clarte, l), p = pct(o.part), pc = pct(o.clarte),
                ofv = l.t("des votes", "of votes"), cl = l.t("netteté", "clarity"),
                ph = photo(&format!("/img/{}.webp", o.id), Some(o.clarte), "thumb")
            ));
        }
    }
    let gap = |a: i32, b: i32, past: bool| {
        let label = if a == b { a.to_string() } else { format!("{a}–{b}") };
        format!(r#"<div class="c-gap{}" aria-hidden="true"><span>{label}</span><i></i></div>"#, if past { " past" } else { "" })
    };
    let mut out = String::new();
    let mut prev = 2005;
    let mut portal = false;
    for (annee, (past, cells)) in &rows {
        if !past && !portal {
            if prev < 2025 {
                out += &gap(prev + 1, 2025, true);
            }
            let _ = write!(
                out,
                r#"<div class="c-portal" role="separator" aria-label="{aria}"><div class="line"><span class="mono">2026</span><div class="bar"></div></div><p class="lbl">{lbl}</p></div>"#,
                aria = l.t("2026, aujourd’hui : le point de bascule", "2026, today: the tipping point"),
                lbl = l.t("Aujourd’hui", "Today")
            );
            portal = true;
            prev = 2026;
        }
        if annee - prev > 1 {
            out += &gap(prev + 1, annee - 1, *past);
        }
        let cells: String = cells.iter().map(|c| c.clone().unwrap_or_else(|| r#"<div class="c-empty" aria-hidden="true"></div>"#.into())).collect();
        let _ = write!(out, r#"<section class="c-row{p}" aria-labelledby="y-{annee}"><h2 id="y-{annee}">{annee}</h2>{cells}</section>"#, p = if *past { " past" } else { "" });
        prev = *annee;
    }
    let heads: String = LANES.iter().map(|x| format!("<span>{}</span>", wing_tag(x, l))).collect();
    let legend: String = [("innovation", "#3C6E9F"), ("decouverte", "#7A5BB0"), ("aventure", "#B86E2A")]
        .iter()
        .map(|(a, c)| format!(r#"<span><i style="background:{c}"></i>{}</span>"#, wing_label(a, l)))
        .collect();
    format!(
        r#"<section class="page"><div class="page-head"><h1 data-scramble>{h}</h1>
<p class="lede">{lede}</p></div>
<div class="musee-tools"><div class="legend" aria-label="{leg}">{legend}</div></div>
<div class="corridor"><div class="lane-heads" aria-hidden="true"><span></span>{heads}</div>{out}</div>
<div class="btn-row" style="margin-top:40px"><a class="btn btn-primary" href="/futur">{vote}</a></div></section>"#,
        h = l.t("Le couloir du temps.", "The corridor of time."),
        lede = l.t(
            "En haut, ce qui a eu lieu. En bas, les futurs, effacés selon les votes.",
            "Above, what happened. Below, the futures, faded by the votes."
        ),
        leg = l.t("Légende", "Legend"),
        vote = l.t("Voter pour un futur", "Vote for a future"),
    )
}

#[allow(clippy::too_many_arguments)]
fn expo_shell(annee: i32, aile: &str, crumb_year: String, main_class: &str, style: String, inner: String, side: String, l: Lang) -> String {
    format!(
        r#"<section class="page"><nav class="crumbs" aria-label="{bc}"><a href="/musee">{mus}</a><span aria-hidden="true">/</span>{crumb_year}</nav>
<div class="expo"><article class="expo-main panel {main_class}" data-aile="{a}"{style}><p class="expo-year">{annee}</p>{w}{inner}</article>
<aside class="expo-side"><div class="artifact panel" data-aile="{a}" data-artifact><div class="glyph-fallback">{icon}</div><span class="artifact-cap">{art} · {cap}</span></div>{side}</aside></div></section>"#,
        a = esc(aile), w = wing_tag(aile, l), icon = icon(aile), cap = wing_label(aile, l).to_uppercase(),
        bc = l.t("Fil d’Ariane", "Breadcrumb"), mus = l.t("Le musée", "The museum"), art = l.t("ARTEFACT", "ARTEFACT")
    )
}

fn expo_past(e: &Past, l: Lang) -> String {
    expo_shell(
        e.annee, &e.aile, format!("<span>{}</span>", e.annee), "past", String::new(),
        format!(r#"<h1>{}</h1><p class="expo-text">{}</p>"#, esc(&e.titre), esc(&e.texte)),
        format!(r#"<a class="btn btn-gold" href="/passe">{}</a>"#, l.t("Revoir le passé", "Replay the past")),
        l,
    )
}

fn expo_future(o: &FutureOption, l: Lang) -> String {
    let side = format!(
        r#"<div class="clarity panel" data-aile="{a}"><div class="clarity-row"><span>{share}</span><b>{p} %</b></div>
<div class="meter" role="img" aria-label="{p} % {ofv}"><span style="--v:{part}"></span></div>
<div class="clarity-row"><span>{cl}</span><b>{c} %</b></div><div class="meter" aria-hidden="true"><span style="--v:{clarte}"></span></div>
<p class="results-meta">{n}</p>
<form method="post" action="/futur/{y}"><button class="btn btn-primary" type="submit" name="choix" value="{lt}" data-vote>{choose}</button></form></div>"#,
        a = esc(&o.aile), p = pct(o.part), part = o.part, c = pct(o.clarte), clarte = o.clarte, n = votes_label(o.votes, l),
        y = o.annee, lt = esc(&o.lettre),
        share = l.t("Part des votes", "Share of votes"), ofv = l.t("des votes", "of votes"), cl = l.t("Netteté", "Clarity"),
        choose = l.t("Choisir ce futur", "Choose this future")
    );
    expo_shell(
        o.annee, &o.aile, format!(r#"<a href="/futur/{0}">{0}</a>"#, o.annee), "future", format!(r#" style="--clarte:{}""#, o.clarte),
        format!(
            r#"<h1>{}</h1><p class="efface">{}</p><p class="sr-only">{}</p>{}"#,
            esc(&o.titre), esc(&o.texte_efface), fade_label(o.clarte, l),
            chemin_block(&o.chemin, l.t("LE CHEMIN · DÈS 2026", "THE PATH · STARTING 2026"), l)
        ),
        side,
        l,
    )
}
