pub mod ecrans;

use crate::musee::Aile;
use axum::http::HeaderMap;
use unicode_width::UnicodeWidthChar;

pub const LARGEUR: usize = 80;

/// curl, wget and httpie, plus any client that doesn't ask for HTML (curl sends `Accept: */*`).
pub fn veut_texte(headers: &HeaderMap, query: Option<&str>) -> bool {
    let q = query.unwrap_or("");
    if q.split('&').any(|p| p == "format=text") {
        return true;
    }
    if q.split('&').any(|p| p == "format=html") {
        return false;
    }
    let accept = headers.get("accept").and_then(|v| v.to_str().ok()).unwrap_or("");
    est_terminal(headers) || !accept.contains("text/html")
}

/// curl, Wget or HTTPie, by User-Agent.
pub fn est_terminal(headers: &HeaderMap) -> bool {
    let ua = headers.get("user-agent").and_then(|v| v.to_str().ok()).unwrap_or("");
    ["curl/", "Wget/", "HTTPie/"].iter().any(|p| ua.starts_with(p))
}

pub fn couleur(code: u8, s: &str) -> String {
    format!("\x1b[38;5;{code}m{s}\x1b[0m")
}

pub fn gras(s: &str) -> String {
    format!("\x1b[1m{s}\x1b[0m")
}

pub fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\x1b' {
            // CSI sequence: ESC [ params final-letter
            for d in it.by_ref() {
                if d.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn w(c: char) -> usize {
    c.width().unwrap_or(0)
}

pub fn largeur(s: &str) -> usize {
    strip_ansi(s).chars().map(w).sum()
}

pub fn tronque(s: &str, max: usize) -> String {
    if largeur(s) <= max {
        return s.to_string();
    }
    let mut out = String::new();
    let mut n = 0;
    for c in s.chars() {
        if n + w(c) + 1 > max {
            break;
        }
        n += w(c);
        out.push(c);
    }
    out.trim_end().to_string() + "…"
}

pub fn pad(s: &str, largeur_voulue: usize) -> String {
    format!("{s}{}", " ".repeat(largeur_voulue.saturating_sub(largeur(s))))
}

pub fn centre(s: &str, largeur_totale: usize) -> String {
    format!("{}{s}", " ".repeat(largeur_totale.saturating_sub(largeur(s)) / 2))
}

pub fn wrap(s: &str, largeur_max: usize) -> Vec<String> {
    let mut lignes = Vec::new();
    let mut ligne = String::new();
    for mot in s.split_whitespace() {
        let mot = tronque(mot, largeur_max);
        if !ligne.is_empty() && largeur(&ligne) + 1 + largeur(&mot) > largeur_max {
            lignes.push(std::mem::take(&mut ligne));
        }
        if !ligne.is_empty() {
            ligne.push(' ');
        }
        ligne.push_str(&mot);
    }
    if !ligne.is_empty() {
        lignes.push(ligne);
    }
    lignes
}

pub fn barre(f: f64, largeur_barre: usize) -> String {
    let n = ((f.clamp(0.0, 1.0) * largeur_barre as f64).round() as usize).min(largeur_barre);
    "█".repeat(n) + &"░".repeat(largeur_barre - n)
}

pub fn couleur_aile(a: Aile) -> u8 {
    match a {
        Aile::Innovation => 214,
        Aile::Decouverte => 45,
        Aile::Aventure => 170,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(ua: &str, accept: &str) -> HeaderMap {
        let mut m = HeaderMap::new();
        if !ua.is_empty() { m.insert("user-agent", ua.parse().unwrap()); }
        if !accept.is_empty() { m.insert("accept", accept.parse().unwrap()); }
        m
    }

    const NAV: &str = "Mozilla/5.0 (Windows NT 10.0) Chrome/140";
    const ACCEPT_NAV: &str = "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8";

    #[test]
    fn curl_detecte() {
        assert!(veut_texte(&h("curl/8.5.0", "*/*"), None));
    }

    #[test]
    fn navigateur_html() {
        assert!(!veut_texte(&h(NAV, ACCEPT_NAV), None));
    }

    #[test]
    fn accept_etoile_sans_ua() {
        assert!(veut_texte(&h("", "*/*"), None));
    }

    #[test]
    fn override_format() {
        assert!(!veut_texte(&h("curl/8.5.0", "*/*"), Some("format=html")));
        assert!(veut_texte(&h(NAV, ACCEPT_NAV), Some("x=1&format=text")));
    }

    #[test]
    fn largeur_accents() {
        assert_eq!(largeur("Découverte ░▒"), 13);
    }

    #[test]
    fn largeur_ignore_ansi() {
        assert_eq!(largeur(&couleur(214, "Fusion")), 6);
        assert_eq!(largeur(&gras(&couleur(45, "été"))), 3);
    }

    #[test]
    fn tronque_accents() {
        let t = tronque("Éradication du paludisme", 10);
        assert!(largeur(&t) <= 10);
        assert!(t.ends_with('…'));
        assert_eq!(tronque("Court", 10), "Court");
    }

    #[test]
    fn wrap_respecte_w() {
        let p = "Grâce à des années d'enregistrements sous-marins, des chercheurs comprennent les premiers mots des cachalots. Le premier dialogue entre deux espèces commence enfin, ici même.";
        let lignes = wrap(p, 30);
        assert!(lignes.len() > 3);
        assert!(lignes.iter().all(|l| largeur(l) <= 30), "{lignes:?}");
        assert_eq!(lignes.join(" "), p);
    }

    #[test]
    fn barre_longueur() {
        let b = barre(0.37, 20);
        assert_eq!(b.chars().filter(|c| *c == '█').count(), 7);
        assert_eq!(b.chars().filter(|c| *c == '░').count(), 13);
    }

    #[test]
    fn pad_et_centre() {
        assert_eq!(largeur(&pad(&couleur(1, "abc"), 10)), 10);
        assert_eq!(largeur(&centre("2026", 80)), 42);
    }
}
