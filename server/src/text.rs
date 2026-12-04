// Version terminal (« curl-moi ça ») : chaque page en texte brut, 80 colonnes, en français ou en anglais
// (curl …?lang=en ou -H 'Accept-Language: en'). Les textes effacés sont exactement ceux de l'API.
use crate::model::{FutureOption, Lang, Step};
use crate::pages::{fade_label, leader, pct, votes_label, wing_label, Page};
use crate::App;
use axum::http::{header, HeaderMap, StatusCode};
use std::fmt::Write;

const W: usize = 80;

fn len(s: &str) -> usize {
    s.chars().count()
}
fn pad(s: &str, w: usize) -> String {
    let n = len(s);
    if n >= w { s.chars().take(w).collect() } else { format!("{s}{}", " ".repeat(w - n)) }
}
/// Coupe un texte en lignes de `w` caractères au plus, sur les espaces.
fn wrap(s: &str, w: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in s.split_whitespace() {
        if !line.is_empty() && len(&line) + 1 + len(word) > w {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
        while len(&line) > w {
            let head: String = line.chars().take(w).collect();
            line = line.chars().skip(w).collect();
            lines.push(head);
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}
fn para(out: &mut String, s: &str, indent: usize) {
    for l in wrap(s, W - indent) {
        let _ = writeln!(out, "{}{l}", " ".repeat(indent));
    }
}
fn bar(v: f64, w: usize) -> String {
    let f = ((v.clamp(0.0, 1.0)) * w as f64).round() as usize;
    format!("{}{}", "█".repeat(f), "░".repeat(w - f))
}
fn rule(c: char) -> String {
    c.to_string().repeat(W)
}
fn title(out: &mut String, kicker: &str, h: &str) {
    let _ = writeln!(out, "\n{kicker}\n{}\n{}\n", h.to_uppercase(), "─".repeat(len(h).min(W)));
}

pub fn render(app: &App, h: &HeaderMap, p: &Page, l: Lang) -> (StatusCode, String) {
    let host = h.get(header::HOST).and_then(|v| v.to_str().ok()).unwrap_or("localhost:8080").to_string();
    // En anglais, on garde ?lang=en dans les commandes proposées.
    let q = if l == Lang::En { "?lang=en" } else { "" };
    let futur = app.futur(l);
    let mut o = String::new();
    let left = l.t("MNÉMOSYNE 2046 · le musée des souvenirs du futur", "MNÉMOSYNE 2046 · the museum of memories from the future");
    let right = format!("{} {} %", l.t("Mémoire collective :", "Collective memory:"), pct(futur.memoire_collective));
    let _ = writeln!(o, "{}{right}", pad(left, W - len(&right)));
    let _ = writeln!(o, "{}", rule('═'));

    let mut status = StatusCode::OK;
    match p {
        Page::Entree => {
            title(&mut o, "> _", l.t("Nous avons vu 2046.", "We have seen 2046."));
            para(&mut o, l.t(
                "Un jour, nous avons tapé n’importe quoi dans le prompt d’une IA obscure. Elle nous a envoyés vingt ans dans le futur : nous y avons vu les grandes réussites de l’Humanité. Puis nous sommes revenus en 2026… et ces souvenirs du futur commencent à s’effacer.",
                "One day, we typed anything into the prompt of an obscure AI. It sent us twenty years into the future, where we saw Humanity’s great achievements. Then we came back to 2026… and those memories of the future are starting to fade.",
            ), 0);
            let _ = writeln!(o);
            para(&mut o, l.t(
                "Bienvenue à Mnémosyne. Un futur ne reste net que si assez de visiteurs le choisissent.",
                "Welcome to Mnémosyne. A future only stays clear if enough visitors choose it.",
            ), 0);
            let _ = writeln!(o, "\n{}\n", l.t("VISITER", "VISIT"));
            for (path, fr, en) in [
                ("/passe", "2006 → 2026 : vingt ans de réussites réelles", "2006 → 2026: twenty years of real achievements"),
                ("/futur", "2030 → 2046 : cinq souvenirs à sauver", "2030 → 2046: five memories to save"),
                ("/futur/2030", "une étape : trois futurs, un vote", "one step: three futures, one vote"),
                ("/futur/bilan", "le 2046 collectif", "our collective 2046"),
                ("/musee", "le couloir du temps, en entier", "the whole corridor of time"),
                ("/expo/<id>", "une exposition", "one exhibit"),
            ] {
                let _ = writeln!(o, "  curl {host}{}{}", pad(&format!("{path}{q}"), 24), l.t(fr, en));
            }
            let _ = writeln!(o, "\n{}\n\n  curl -L -d choix=a {host}/futur/2030{q}", l.t("VOTER", "VOTE"));
            let _ = writeln!(o, "  {} curl -H 'Content-Type: application/json' -d '{{\"choix\":\"a\"}}' {host}/api/futur/2030", l.t("(JSON :", "(JSON:"));
            if l == Lang::Fr {
                let _ = writeln!(o, "\nIn English: curl {host}/?lang=en");
            }
        }
        Page::Passe => {
            title(&mut o, l.t("LE PASSÉ · 2006 → 2026", "THE PAST · 2006 → 2026"), l.t("Vingt ans de réussites.", "Twenty years of achievements."));
            for e in app.passe(l) {
                let _ = writeln!(o, "{} · {} · {}", e.annee, wing_label(&e.aile, l).to_uppercase(), e.titre);
                para(&mut o, &e.texte, 2);
                let _ = writeln!(o, "  → curl {host}/expo/{}{q}\n", e.id);
            }
            portal(&mut o, l);
            let _ = writeln!(o, "\n{} curl {host}/futur{q}", l.t("La suite :", "What comes next:"));
        }
        Page::Futur => {
            title(&mut o, l.t("ÉCRIRE LE FUTUR · 2030 → 2046", "WRITE THE FUTURE · 2030 → 2046"), l.t("Cinq souvenirs à sauver.", "Five memories to save."));
            para(&mut o, l.t(
                "À chaque étape, trois réussites possibles. Chaque choix est un vote : un futur ne reste clair que si assez de gens le choisissent.",
                "At each step, three possible achievements. Every choice is a vote: a future only stays clear if enough people choose it.",
            ), 0);
            let _ = writeln!(o, "\n{}  {}  {} %\n", pad(l.t("Mémoire collective", "Collective memory"), 18), bar(futur.memoire_collective, 40), pct(futur.memoire_collective));
            for s in &futur.etapes {
                let _ = writeln!(o, "  {}   {} {}", s.annee, l.t("en tête :", "leading:"), leader(s).titre);
                let _ = writeln!(o, "         → curl {host}/futur/{}{q}", s.annee);
            }
        }
        Page::Etape(a, mine) => etape(&mut o, futur.etapes.iter().find(|s| s.annee == *a).unwrap(), mine.as_deref(), None, &host, l, q),
        Page::Erreur(a, msg) => match futur.etapes.iter().find(|s| s.annee == *a) {
            Some(s) => etape(&mut o, s, None, Some(msg), &host, l, q),
            None => status = not_found(&mut o, &host, l, q),
        },
        Page::Bilan => {
            title(&mut o, l.t("VOTRE 2046", "YOUR 2046"), l.t("Le futur que nous gardons net.", "The future we keep clear."));
            for s in &futur.etapes {
                let ld = leader(s);
                let _ = writeln!(o, "{}  {}  [{}]  {} % {}", s.annee, ld.titre, wing_label(&ld.aile, l), pct(ld.part), l.t("des votes", "of votes"));
                if let Some(c) = &ld.chemin {
                    for (i, x) in c.iter().enumerate() {
                        let _ = writeln!(o, "      {}. {x}", i + 1);
                    }
                }
                let _ = writeln!(o);
            }
            let _ = writeln!(o, "{} {} %", l.t("Mémoire collective :", "Collective memory:"), pct(futur.memoire_collective));
        }
        Page::Musee => musee(&mut o, app, &futur.etapes, &host, l, q),
        Page::Expo(id) => match app.musee.expo(id, &app.votes(), l) {
            Some(crate::model::Expo::Past(e)) => {
                title(&mut o, &format!("{} · {} · {}", e.annee, wing_label(&e.aile, l).to_uppercase(), l.t("PASSÉ", "PAST")), &e.titre);
                para(&mut o, &e.texte, 0);
            }
            Some(crate::model::Expo::Future(f)) => {
                title(&mut o, &format!("{} · {} · {}", f.annee, wing_label(&f.aile, l).to_uppercase(), l.t("FUTUR POSSIBLE", "POSSIBLE FUTURE")), &f.titre);
                para(&mut o, &f.texte_efface, 0);
                let _ = writeln!(o, "\n{}", fade_label(f.clarte, l));
                stats(&mut o, &f, l);
                chemin(&mut o, &f, l);
                let _ = writeln!(o, "\n{} curl -L -d choix={} {host}/futur/{}{q}", l.t("Voter :", "Vote:"), f.lettre, f.annee);
            }
            None => status = not_found(&mut o, &host, l, q),
        },
        Page::NotFound => status = not_found(&mut o, &host, l, q),
    }
    let _ = writeln!(o, "\n{}\n/ · /passe · /futur · /futur/2030…2046 · /futur/bilan · /musee · /expo/<id>   (?lang=fr|en)", rule('─'));
    (status, o)
}

fn not_found(o: &mut String, host: &str, l: Lang, q: &str) -> StatusCode {
    title(o, l.t("ERREUR 404", "ERROR 404"), l.t("Ce souvenir n’existe pas.", "This memory does not exist."));
    let _ = writeln!(
        o,
        "{}\n{} curl {host}/musee{q}",
        l.t("Ni dans le passé, ni dans les futurs possibles.", "Not in the past, nor in any possible future."),
        l.t("Retour au musée :", "Back to the museum:")
    );
    StatusCode::NOT_FOUND
}

fn portal(o: &mut String, l: Lang) {
    let label = format!(" {} ", l.t("2026 · AUJOURD’HUI", "2026 · TODAY"));
    let side = (W - len(&label)) / 2;
    let _ = writeln!(o, "{}{label}{}", "━".repeat(side), "━".repeat(W - side - len(&label)));
}

fn stats(o: &mut String, f: &FutureOption, l: Lang) {
    let _ = writeln!(o, "  {}{}  {:>3} %  ({})", pad("Votes", 10), bar(f.part, 30), pct(f.part), votes_label(f.votes, l));
    let _ = writeln!(o, "  {}{}  {:>3} %", pad(l.t("Netteté", "Clarity"), 10), bar(f.clarte, 30), pct(f.clarte));
}
fn chemin(o: &mut String, f: &FutureOption, l: Lang) {
    if let Some(c) = &f.chemin {
        let _ = writeln!(o, "\n  {}", l.t("LE CHEMIN · DÈS 2026", "THE PATH · STARTING 2026"));
        for (i, x) in c.iter().enumerate() {
            let _ = writeln!(o, "    {}. {x}", i + 1);
        }
    }
}

fn etape(o: &mut String, s: &Step, mine: Option<&str>, err: Option<&str>, host: &str, l: Lang, q: &str) {
    title(o, &format!("{} · {} {}", l.t("ÉCRIRE LE FUTUR", "WRITE THE FUTURE"), l.t("ÉTAPE", "STEP"), s.annee), &s.annee.to_string());
    if let Some(e) = err {
        let _ = writeln!(o, "/!\\ {e}\n");
    }
    if let Some(m) = mine {
        let _ = writeln!(o, "{} {}. {}\n", l.t("Vote enregistré pour", "Vote recorded for"), m.to_uppercase(), l.t("Merci !", "Thank you!"));
    }
    for f in &s.options {
        let _ = writeln!(
            o,
            "[{}] {} · {}{}",
            f.lettre.to_uppercase(),
            wing_label(&f.aile, l).to_uppercase(),
            f.titre,
            if f.chemin.is_some() { l.t("   ★ en tête", "   ★ leading") } else { "" }
        );
        para(o, &f.texte_efface, 4);
        stats(o, f, l);
        chemin(o, f, l);
        let _ = writeln!(o);
    }
    let _ = writeln!(o, "{} curl -L -d choix=a {host}/futur/{}{q}   ({})", l.t("Voter :", "Vote:"), s.annee, l.t("a, b ou c", "a, b or c"));
    let next = [2030, 2034, 2038, 2042, 2046].into_iter().find(|y| *y > s.annee);
    match next {
        Some(n) => { let _ = writeln!(o, "{} curl {host}/futur/{n}{q}", l.t("Suite :", "Next:")); }
        None => { let _ = writeln!(o, "{} curl {host}/futur/bilan{q}", l.t("Bilan :", "Summary:")); }
    }
}

fn musee(o: &mut String, app: &App, etapes: &[Step], host: &str, l: Lang, q: &str) {
    title(o, l.t("LE MUSÉE · 2006 → 2046", "THE MUSEUM · 2006 → 2046"), l.t("Le couloir du temps.", "The corridor of time."));
    const YC: usize = 7;
    const CW: usize = 24; // 7 + 3 × 24 = 79 colonnes
    let lanes = ["innovation", "decouverte", "aventure"];
    let mut head = pad("", YC);
    for x in lanes {
        head += &pad(&wing_label(x, l).to_uppercase(), CW);
    }
    let _ = writeln!(o, "{}", head.trim_end());
    let _ = writeln!(o, "{}", rule('─'));
    let row = |o: &mut String, annee: i32, cells: [Vec<String>; 3]| {
        let n = cells.iter().map(|c| c.len()).max().unwrap_or(0).max(1);
        for i in 0..n {
            let y = if i == 0 { annee.to_string() } else { String::new() };
            let mut line = pad(&y, YC);
            for c in &cells {
                line += &pad(c.get(i).map(String::as_str).unwrap_or(""), CW);
            }
            let _ = writeln!(o, "{}", line.trim_end());
        }
        let _ = writeln!(o);
    };
    let passe = app.passe(l);
    let mut years: Vec<i32> = passe.iter().map(|p| p.annee).collect();
    years.dedup();
    for y in years {
        let mut cells: [Vec<String>; 3] = Default::default();
        for p in passe.iter().filter(|p| p.annee == y) {
            if let Some(i) = lanes.iter().position(|x| *x == p.aile) {
                cells[i] = wrap(&p.titre, CW - 2);
            }
        }
        row(o, y, cells);
    }
    portal(o, l);
    let _ = writeln!(o);
    for s in etapes {
        let mut cells: [Vec<String>; 3] = Default::default();
        for f in &s.options {
            if let Some(i) = lanes.iter().position(|x| *x == f.aile) {
                let mut c = wrap(&f.titre, CW - 2);
                c.push(format!("{} {:>3} %{}", bar(f.clarte, 8), pct(f.part), if f.chemin.is_some() { " ★" } else { "" }));
                cells[i] = c;
            }
        }
        row(o, s.annee, cells);
    }
    let _ = writeln!(o, "{}", l.t(
        "████ netteté (votes ÷ votes du leader) · % part des votes · ★ en tête",
        "████ clarity (votes ÷ leader’s votes) · % share of votes · ★ leading",
    ));
    let _ = writeln!(o, "{} curl {host}/expo/<id>{q}   ex. curl {host}/expo/smartphone-2007{q}", l.t("Une exposition :", "One exhibit:"));
}
