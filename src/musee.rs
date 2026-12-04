use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Aile {
    Innovation,
    Decouverte,
    Aventure,
}

impl Aile {
    pub fn libelle(&self) -> &'static str {
        match self {
            Aile::Innovation => "INNOVATIONS",
            Aile::Decouverte => "DÉCOUVERTES",
            Aile::Aventure => "AVENTURES HUMAINES",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Passe {
    pub id: String,
    pub annee: u16,
    pub aile: Aile,
    pub titre: String,
    pub texte: String,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default, skip_serializing)]
    pub en: Option<Traduction>,
}

/// English texts of an item. `chemin` stays empty for the past.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Traduction {
    pub titre: String,
    pub texte: String,
    #[serde(default)]
    pub chemin: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionFutur {
    pub id: String,
    pub lettre: char,
    pub aile: Aile,
    pub titre: String,
    pub texte: String,
    pub chemin: Vec<String>,
    #[serde(default, skip_serializing)]
    pub en: Option<Traduction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Etape {
    pub annee: u16,
    pub options: Vec<OptionFutur>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Musee {
    pub passe: Vec<Passe>,
    pub futur: Vec<Etape>,
}

pub const ANNEES_FUTUR: [u16; 5] = [2030, 2034, 2038, 2042, 2046];
const ORDRE: [(char, Aile); 3] = [('a', Aile::Innovation), ('b', Aile::Decouverte), ('c', Aile::Aventure)];

fn longueur(err: &mut Vec<String>, id: &str, champ: &str, s: &str, max: usize) {
    let n = s.chars().count();
    if n == 0 || n > max {
        err.push(format!("{id}: {champ} fait {n} caractères (1 à {max} attendus)"));
    }
}

/// Same limits in both languages: the 80-column screens hold a 40-character title and a 280-character text.
fn textes(err: &mut Vec<String>, id: &str, titre: &str, texte: &str, chemin: Option<&[String]>) {
    longueur(err, id, "titre", titre, 40);
    longueur(err, id, "texte", texte, 280);
    if let Some(chemin) = chemin {
        if chemin.len() != 3 {
            err.push(format!("{id}: chemin a {} étapes (3 attendues)", chemin.len()));
        }
        for c in chemin {
            longueur(err, id, "chemin", c, 60);
        }
    }
}

fn traduction<'a>(err: &mut Vec<String>, id: &str, en: Option<&'a Traduction>) -> Option<&'a Traduction> {
    if en.is_none() {
        err.push(format!("{id}: traduction anglaise (en) manquante"));
    }
    en
}

impl Musee {
    pub fn charger(path: &Path) -> anyhow::Result<Musee> {
        let mut m: Musee = serde_json::from_str(&std::fs::read_to_string(path)?)?;
        m.passe.sort_by_key(|p| p.annee);
        m.valider().map_err(|e| anyhow::anyhow!("contenu invalide :\n{}", e.join("\n")))?;
        Ok(m)
    }

    pub fn valider(&self) -> Result<(), Vec<String>> {
        let mut err = Vec::new();
        let mut ids = HashSet::new();
        for p in &self.passe {
            if !ids.insert(p.id.as_str()) {
                err.push(format!("{}: id en double", p.id));
            }
            if !(2006..=2026).contains(&p.annee) {
                err.push(format!("{}: année {} hors de 2006–2026", p.id, p.annee));
            }
            textes(&mut err, &p.id, &p.titre, &p.texte, None);
            if let Some(t) = traduction(&mut err, &p.id, p.en.as_ref()) {
                textes(&mut err, &p.id, &t.titre, &t.texte, None);
            }
        }
        let annees: Vec<u16> = self.futur.iter().map(|e| e.annee).collect();
        if annees != ANNEES_FUTUR {
            err.push(format!("futur : années {annees:?}, attendu {ANNEES_FUTUR:?}"));
        }
        for e in &self.futur {
            let ordre: Vec<(char, Aile)> = e.options.iter().map(|o| (o.lettre, o.aile)).collect();
            if ordre != ORDRE {
                err.push(format!("{} : options attendues a/innovation, b/decouverte, c/aventure", e.annee));
            }
            for o in &e.options {
                if !ids.insert(o.id.as_str()) {
                    err.push(format!("{}: id en double", o.id));
                }
                textes(&mut err, &o.id, &o.titre, &o.texte, Some(&o.chemin));
                if let Some(t) = traduction(&mut err, &o.id, o.en.as_ref()) {
                    textes(&mut err, &o.id, &t.titre, &t.texte, Some(&t.chemin));
                }
            }
        }
        if err.is_empty() { Ok(()) } else { Err(err) }
    }

    /// The same museum with the English texts in place of the French ones (same ids, so the votes are shared).
    pub fn en(&self) -> Musee {
        let mut m = self.clone();
        for p in &mut m.passe {
            if let Some(t) = p.en.take() {
                (p.titre, p.texte) = (t.titre, t.texte);
            }
        }
        for o in m.futur.iter_mut().flat_map(|e| &mut e.options) {
            if let Some(t) = o.en.take() {
                (o.titre, o.texte, o.chemin) = (t.titre, t.texte, t.chemin);
            }
        }
        m
    }

    pub fn etape(&self, annee: u16) -> Option<&Etape> {
        self.futur.iter().find(|e| e.annee == annee)
    }

    pub fn option(&self, id: &str) -> Option<(&Etape, &OptionFutur)> {
        self.futur.iter().find_map(|e| e.options.iter().find(|o| o.id == id).map(|o| (e, o)))
    }

    pub fn passe_par_id(&self, id: &str) -> Option<&Passe> {
        self.passe.iter().find(|p| p.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn reel() -> Musee {
        Musee::charger(Path::new("data/musee.json")).expect("data/musee.json doit être valide")
    }

    #[test]
    fn contenu_reel_valide() {
        reel();
    }

    #[test]
    fn futur_a_5_etapes() {
        let annees: Vec<u16> = reel().futur.iter().map(|e| e.annee).collect();
        assert_eq!(annees, vec![2030, 2034, 2038, 2042, 2046]);
    }

    #[test]
    fn lettres_et_ailes_dans_l_ordre() {
        for e in reel().futur {
            let v: Vec<(char, Aile)> = e.options.iter().map(|o| (o.lettre, o.aile)).collect();
            assert_eq!(v, vec![('a', Aile::Innovation), ('b', Aile::Decouverte), ('c', Aile::Aventure)]);
        }
    }

    #[test]
    fn valider_refuse_titre_trop_long() {
        let mut m = reel();
        m.futur[0].options[0].titre = "x".repeat(41);
        let err = m.valider().unwrap_err().join("\n");
        assert!(err.contains(&m.futur[0].options[0].id), "{err}");
    }

    #[test]
    fn valider_refuse_chemin_de_2() {
        let mut m = reel();
        m.futur[1].options[2].chemin.pop();
        assert!(m.valider().is_err());
    }

    #[test]
    fn version_anglaise_remplace_les_textes_et_garde_les_ids() {
        let m = reel();
        let en = m.en();
        let o = &en.futur[0].options[0];
        assert_eq!((o.id.as_str(), o.titre.as_str()), ("batteries-sel-2030", "Salt batteries for everyone"));
        assert_eq!(o.chemin[0], "Learn the basics of electricity and solar power");
        assert_eq!(en.passe[0].titre, "The touchscreen smartphone");
        assert_eq!(en.passe[0].image, m.passe[0].image);
    }

    #[test]
    fn valider_refuse_traduction_manquante() {
        let mut m = reel();
        m.passe[0].en = None;
        let err = m.valider().unwrap_err().join("\n");
        assert!(err.contains(&m.passe[0].id), "{err}");
    }

    #[test]
    fn valider_refuse_chemin_anglais_de_2() {
        let mut m = reel();
        m.futur[0].options[0].en.as_mut().unwrap().chemin.pop();
        assert!(m.valider().is_err());
    }

    #[test]
    fn valider_refuse_id_duplique() {
        let mut m = reel();
        m.passe[1].id = m.passe[0].id.clone();
        assert!(m.valider().is_err());
    }
}
