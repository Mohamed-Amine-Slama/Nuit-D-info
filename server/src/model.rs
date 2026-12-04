// Contenu (data/musee.json), votes, calcul de la netteté et du texte effacé.
// Toute la logique du fondu vit ici : le web et la version curl affichent les mêmes lettres.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Fr,
    En,
}
impl Lang {
    pub fn code(self) -> &'static str {
        match self { Lang::Fr => "fr", Lang::En => "en" }
    }
    /// Choisit la chaîne de la langue : L(fr, en).
    pub fn t<'a>(self, fr: &'a str, en: &'a str) -> &'a str {
        match self { Lang::Fr => fr, Lang::En => en }
    }
}

/// Traduction facultative d'une exposition (data/musee.json : "en": { titre, texte, chemin }).
#[derive(Deserialize, Clone, Debug, Default)]
pub struct Tr {
    pub titre: String,
    pub texte: String,
    #[serde(default)]
    pub chemin: Option<Vec<String>>,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Past {
    pub id: String,
    pub annee: i32,
    pub aile: String,
    pub titre: String,
    pub texte: String,
    pub image: Option<String>,
    #[serde(default, skip_serializing)]
    pub en: Option<Tr>,
}
impl Past {
    pub fn localized(&self, lang: Lang) -> Past {
        let mut p = self.clone();
        if let (Lang::En, Some(t)) = (lang, &self.en) {
            p.titre = t.titre.clone();
            p.texte = t.texte.clone();
        }
        p
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct OptDef {
    pub id: String,
    pub lettre: String,
    pub aile: String,
    pub titre: String,
    pub texte: String,
    pub chemin: Vec<String>,
    #[serde(default)]
    pub en: Option<Tr>,
}
impl OptDef {
    fn text(&self, lang: Lang) -> (&str, &str, &Vec<String>) {
        match (lang, &self.en) {
            (Lang::En, Some(t)) => (&t.titre, &t.texte, t.chemin.as_ref().unwrap_or(&self.chemin)),
            _ => (&self.titre, &self.texte, &self.chemin),
        }
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct StepDef {
    pub annee: i32,
    pub options: Vec<OptDef>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Musee {
    pub passe: Vec<Past>,
    pub futur: Vec<StepDef>,
}

#[derive(Serialize, Clone, Debug)]
pub struct FutureOption {
    pub id: String,
    pub annee: i32,
    pub lettre: String,
    pub aile: String,
    pub titre: String,
    pub texte_efface: String,
    pub votes: u64,
    pub part: f64,
    pub clarte: f64,
    pub chemin: Option<Vec<String>>,
}

#[derive(Serialize, Clone, Debug)]
pub struct Step {
    pub annee: i32,
    pub options: Vec<FutureOption>,
}

#[derive(Serialize, Clone, Debug)]
pub struct Futur {
    pub memoire_collective: f64,
    pub etapes: Vec<Step>,
}

/// Une exposition : passée (texte complet) ou future (texte effacé).
#[derive(Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum Expo {
    Past(Past),
    Future(FutureOption),
}

pub const CLARTE_MIN: f64 = 0.15;
fn round_to(x: f64, d: i32) -> f64 {
    let m = 10f64.powi(d);
    (x * m).round() / m
}

impl Musee {
    pub fn load(path: &std::path::Path) -> Result<Musee, String> {
        let txt = std::fs::read_to_string(path).map_err(|e| format!("lecture de {} : {e}", path.display()))?;
        let mut m: Musee = serde_json::from_str(&txt).map_err(|e| format!("{} invalide : {e}", path.display()))?;
        m.passe.sort_by_key(|p| p.annee);
        m.futur.sort_by_key(|s| s.annee);
        for s in &mut m.futur {
            s.options.sort_by(|a, b| a.lettre.cmp(&b.lettre));
        }
        Ok(m)
    }

    pub fn step_def(&self, annee: i32) -> Option<&StepDef> {
        self.futur.iter().find(|s| s.annee == annee)
    }

    /// Calcule une étape à partir des votes.
    pub fn passe(&self, lang: Lang) -> Vec<Past> {
        self.passe.iter().map(|p| p.localized(lang)).collect()
    }

    pub fn step(&self, def: &StepDef, votes: &HashMap<String, u64>, lang: Lang) -> Step {
        let counts: Vec<u64> = def.options.iter().map(|o| *votes.get(&o.id).unwrap_or(&0)).collect();
        let max = counts.iter().copied().max().unwrap_or(0);
        let total: u64 = counts.iter().sum();
        // Le leader (celui qui révèle le chemin) : le plus voté ; en cas d'égalité, la première lettre.
        let leader = counts.iter().position(|&c| c == max).unwrap_or(0);
        let options = def
            .options
            .iter()
            .zip(&counts)
            .enumerate()
            .map(|(i, (o, &n))| {
                let (titre, texte, chemin) = o.text(lang);
                let clarte = if max == 0 { 1.0 } else { round_to((n as f64 / max as f64).max(CLARTE_MIN), 2) };
                FutureOption {
                    id: o.id.clone(),
                    annee: def.annee,
                    lettre: o.lettre.clone(),
                    aile: o.aile.clone(),
                    titre: titre.to_string(),
                    texte_efface: efface(&o.id, texte, clarte),
                    votes: n,
                    part: if total == 0 { 0.0 } else { round_to(n as f64 / total as f64, 4) },
                    clarte,
                    chemin: if i == leader { Some(chemin.clone()) } else { None },
                }
            })
            .collect();
        Step { annee: def.annee, options }
    }

    pub fn futur(&self, votes: &HashMap<String, u64>, lang: Lang) -> Futur {
        let etapes: Vec<Step> = self.futur.iter().map(|d| self.step(d, votes, lang)).collect();
        let all: Vec<f64> = etapes.iter().flat_map(|s| s.options.iter().map(|o| o.clarte)).collect();
        let memoire_collective = if all.is_empty() { 1.0 } else { round_to(all.iter().sum::<f64>() / all.len() as f64, 2) };
        Futur { memoire_collective, etapes }
    }

    pub fn expo(&self, id: &str, votes: &HashMap<String, u64>, lang: Lang) -> Option<Expo> {
        if let Some(p) = self.passe.iter().find(|p| p.id == id) {
            return Some(Expo::Past(p.localized(lang)));
        }
        let def = self.futur.iter().find(|s| s.options.iter().any(|o| o.id == id))?;
        self.step(def, votes, lang).options.into_iter().find(|o| o.id == id).map(Expo::Future)
    }
}

/// Texte effacé : certaines lettres remplacées par ░ ▒ ▓ █, selon la netteté.
/// Déterministe (même id + même netteté → mêmes lettres) et monotone : quand la netteté
/// baisse, les lettres déjà effacées le restent et d'autres s'ajoutent.
pub fn efface(id: &str, texte: &str, clarte: f64) -> String {
    if clarte >= 1.0 {
        return texte.to_string();
    }
    const BLOCS: [char; 4] = ['░', '▒', '▓', '█'];
    let p = ((1.0 - clarte) * 0.8).clamp(0.0, 0.9);
    texte
        .chars()
        .enumerate()
        .map(|(i, c)| {
            if !c.is_alphanumeric() {
                return c;
            }
            let h = hash(id, i as u64);
            let u = (h >> 11) as f64 / (1u64 << 53) as f64;
            if u < p { BLOCS[(h & 3) as usize] } else { c }
        })
        .collect()
}

fn hash(id: &str, i: u64) -> u64 {
    // FNV-1a puis mélange splitmix64.
    let mut h: u64 = 0xcbf29ce484222325;
    for b in id.bytes().chain(i.to_le_bytes()) {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d049bb133111eb);
    h ^ (h >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn efface_net_et_monotone() {
        let t = "En 2030, une petite étoile artificielle a allumé ses premières ampoules.";
        assert_eq!(efface("x", t, 1.0), t);
        let a = efface("x", t, 0.65);
        let b = efface("x", t, 0.15);
        assert_eq!(a.chars().count(), t.chars().count());
        for ((ca, cb), ct) in a.chars().zip(b.chars()).zip(t.chars()) {
            if ca != ct { assert_ne!(cb, ct, "une lettre effacée doit le rester"); }
            if !ct.is_alphanumeric() { assert_eq!(ca, ct); }
        }
        assert!(b.chars().filter(|c| "░▒▓█".contains(*c)).count() > a.chars().filter(|c| "░▒▓█".contains(*c)).count());
    }

    #[test]
    fn clarte_et_chemin() {
        let m = Musee {
            passe: vec![],
            futur: vec![StepDef {
                annee: 2030,
                options: ["a", "b", "c"].iter().map(|l| OptDef {
                    id: format!("o{l}"), lettre: l.to_string(), aile: "innovation".into(),
                    titre: "T".into(), texte: "Texte".into(), chemin: vec!["1".into(), "2".into(), "3".into()], en: None,
                }).collect(),
            }],
        };
        let votes = HashMap::from([("oa".to_string(), 10), ("ob".to_string(), 40), ("oc".to_string(), 2)]);
        let f = m.futur(&votes, Lang::Fr);
        let o = &f.etapes[0].options;
        assert_eq!(o[1].clarte, 1.0);
        assert_eq!(o[0].clarte, 0.25);
        assert_eq!(o[2].clarte, CLARTE_MIN);
        assert!(o[1].chemin.is_some() && o[0].chemin.is_none() && o[2].chemin.is_none());
        assert!((o.iter().map(|x| x.part).sum::<f64>() - 1.0).abs() < 0.001);
    }
}
