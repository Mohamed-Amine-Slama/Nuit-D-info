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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionFutur {
    pub id: String,
    pub lettre: char,
    pub aile: Aile,
    pub titre: String,
    pub texte: String,
    pub chemin: Vec<String>,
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
            longueur(&mut err, &p.id, "titre", &p.titre, 40);
            longueur(&mut err, &p.id, "texte", &p.texte, 280);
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
                longueur(&mut err, &o.id, "titre", &o.titre, 40);
                longueur(&mut err, &o.id, "texte", &o.texte, 280);
                if o.chemin.len() != 3 {
                    err.push(format!("{}: chemin a {} étapes (3 attendues)", o.id, o.chemin.len()));
                }
                for c in &o.chemin {
                    longueur(&mut err, &o.id, "chemin", c, 60);
                }
            }
        }
        if err.is_empty() { Ok(()) } else { Err(err) }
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
    fn valider_refuse_id_duplique() {
        let mut m = reel();
        m.passe[1].id = m.passe[0].id.clone();
        assert!(m.valider().is_err());
    }
}
