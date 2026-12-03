use crate::efface::{efface, fnv1a};
use crate::musee::{Aile, Musee};
use serde::Serialize;
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const COOLDOWN: Duration = Duration::from_secs(3);
pub const PLANCHER: f64 = 0.15;

// shortcut: votes live in memory + one JSON file, so a single server instance only; move to SQLite/Postgres for replicas.
pub struct VoteStore {
    compteurs: Mutex<HashMap<String, u32>>,
    recents: Mutex<HashMap<(IpAddr, u16), Instant>>,
    path: PathBuf,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErreurVote {
    EtapeInconnue,
    ChoixInvalide,
    TropRapide,
}

#[derive(Debug, Clone, Serialize)]
pub struct OptionVue {
    pub id: String,
    pub annee: u16,
    pub lettre: char,
    pub aile: Aile,
    pub titre: String,
    pub texte_efface: String,
    pub votes: u32,
    pub part: f64,
    pub clarte: f64,
    pub chemin: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EtapeVue {
    pub annee: u16,
    pub options: Vec<OptionVue>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FuturVue {
    pub memoire_collective: f64,
    pub etapes: Vec<EtapeVue>,
}

/// "a", " A ", "b\n" → Some('a'|'b'); anything that is not a single letter → None.
pub fn lettre_choix(s: &str) -> Option<char> {
    let mut it = s.trim().chars();
    let c = it.next()?.to_ascii_lowercase();
    it.next().is_none().then_some(c)
}

fn graine(id: &str) -> u32 {
    3 + (fnv1a(id.as_bytes()) % 10) as u32
}

impl VoteStore {
    pub fn ouvrir(path: PathBuf, musee: &Musee) -> VoteStore {
        let mut compteurs: HashMap<String, u32> = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        for o in musee.futur.iter().flat_map(|e| &e.options) {
            compteurs.entry(o.id.clone()).or_insert_with(|| graine(&o.id));
        }
        let store = VoteStore { compteurs: Mutex::new(HashMap::new()), recents: Mutex::new(HashMap::new()), path };
        if let Err(e) = store.sauver(&compteurs) {
            eprintln!("votes : écriture impossible ({e})");
        }
        *store.compteurs.lock().unwrap() = compteurs;
        store
    }

    fn sauver(&self, compteurs: &HashMap<String, u32>) -> std::io::Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec(compteurs)?)?;
        std::fs::rename(tmp, &self.path)
    }

    pub fn voter(&self, musee: &Musee, annee: u16, lettre: char, ip: IpAddr) -> Result<(), ErreurVote> {
        let etape = musee.etape(annee).ok_or(ErreurVote::EtapeInconnue)?;
        let option = etape.options.iter().find(|o| o.lettre == lettre).ok_or(ErreurVote::ChoixInvalide)?;
        let mut recents = self.recents.lock().unwrap();
        recents.retain(|_, t| t.elapsed() < COOLDOWN);
        if recents.get(&(ip, annee)).is_some_and(|t| t.elapsed() < COOLDOWN) {
            return Err(ErreurVote::TropRapide);
        }
        let mut compteurs = self.compteurs.lock().unwrap();
        *compteurs.entry(option.id.clone()).or_insert(0) += 1;
        if let Err(e) = self.sauver(&compteurs) {
            eprintln!("votes : écriture impossible ({e})");
        }
        recents.insert((ip, annee), Instant::now());
        Ok(())
    }

    pub fn votes(&self, id: &str) -> u32 {
        self.compteurs.lock().unwrap().get(id).copied().unwrap_or(0)
    }

    #[cfg(test)]
    fn definir(&self, id: &str, n: u32) {
        self.compteurs.lock().unwrap().insert(id.to_string(), n);
    }

    pub fn vue_etape(&self, musee: &Musee, annee: u16) -> Option<EtapeVue> {
        let etape = musee.etape(annee)?;
        let votes: Vec<u32> = etape.options.iter().map(|o| self.votes(&o.id)).collect();
        let max = votes.iter().copied().max().unwrap_or(0);
        let total: u32 = votes.iter().sum();
        let options = etape
            .options
            .iter()
            .zip(votes)
            .map(|(o, v)| {
                let clarte = if max == 0 { 1.0 } else { (v as f64 / max as f64).max(PLANCHER) };
                OptionVue {
                    id: o.id.clone(),
                    annee,
                    lettre: o.lettre,
                    aile: o.aile,
                    titre: o.titre.clone(),
                    texte_efface: efface(&o.id, &o.texte, clarte),
                    votes: v,
                    part: if total == 0 { 1.0 / 3.0 } else { v as f64 / total as f64 },
                    clarte,
                    chemin: (v == max).then(|| o.chemin.clone()),
                }
            })
            .collect();
        Some(EtapeVue { annee, options })
    }

    pub fn vue_option(&self, musee: &Musee, id: &str) -> Option<OptionVue> {
        let (etape, _) = musee.option(id)?;
        self.vue_etape(musee, etape.annee)?.options.into_iter().find(|o| o.id == id)
    }

    pub fn vue_futur(&self, musee: &Musee) -> FuturVue {
        let etapes: Vec<EtapeVue> = musee.futur.iter().filter_map(|e| self.vue_etape(musee, e.annee)).collect();
        let clartes: Vec<f64> = etapes.iter().flat_map(|e| e.options.iter().map(|o| o.clarte)).collect();
        let memoire_collective = if clartes.is_empty() { 1.0 } else { clartes.iter().sum::<f64>() / clartes.len() as f64 };
        FuturVue { memoire_collective, etapes }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn musee() -> Musee {
        Musee::charger(Path::new("data/musee.json")).unwrap()
    }

    fn chemin_tmp(nom: &str) -> PathBuf {
        let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("mnemo-{nom}-{n}")).join("votes.json")
    }

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn seed_si_fichier_absent() {
        let m = musee();
        let p = chemin_tmp("seed");
        let s = VoteStore::ouvrir(p.clone(), &m);
        for e in &m.futur {
            for o in &e.options {
                assert!((3..=12).contains(&s.votes(&o.id)), "{}", o.id);
            }
        }
        assert!(p.exists());
    }

    #[test]
    fn fichier_corrompu_reseed() {
        let m = musee();
        let p = chemin_tmp("corrompu");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "{").unwrap();
        let s = VoteStore::ouvrir(p, &m);
        assert!(s.votes(&m.futur[0].options[0].id) >= 3);
    }

    #[test]
    fn vote_incremente_et_persiste() {
        let m = musee();
        let p = chemin_tmp("persiste");
        let id = m.futur[0].options[0].id.clone();
        let avant = VoteStore::ouvrir(p.clone(), &m).votes(&id);
        VoteStore::ouvrir(p.clone(), &m).voter(&m, 2030, 'a', ip("1.2.3.4")).unwrap();
        assert_eq!(VoteStore::ouvrir(p, &m).votes(&id), avant + 1);
    }

    #[test]
    fn meneur_clarte_1_et_chemin() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("meneur"), &m);
        s.definir("batteries-sel-2030", 50);
        s.definir("depistage-goutte-2030", 10);
        s.definir("atlantique-electrique-2030", 5);
        let v = s.vue_etape(&m, 2030).unwrap();
        assert_eq!(v.options[0].clarte, 1.0);
        assert!(v.options[0].chemin.is_some());
        assert!(v.options[1].chemin.is_none() && v.options[2].chemin.is_none());
        assert!((v.options[1].clarte - 0.2).abs() < 1e-9);
    }

    #[test]
    fn plancher_0_15() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("plancher"), &m);
        s.definir("batteries-sel-2030", 100);
        s.definir("depistage-goutte-2030", 1);
        assert_eq!(s.vue_etape(&m, 2030).unwrap().options[1].clarte, 0.15);
    }

    #[test]
    fn parts_somme_1() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("parts"), &m);
        let somme: f64 = s.vue_etape(&m, 2038).unwrap().options.iter().map(|o| o.part).sum();
        assert!((somme - 1.0).abs() < 1e-9);
    }

    #[test]
    fn trop_rapide() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("rapide"), &m);
        s.voter(&m, 2030, 'b', ip("9.9.9.9")).unwrap();
        assert_eq!(s.voter(&m, 2030, 'c', ip("9.9.9.9")), Err(ErreurVote::TropRapide));
        assert_eq!(s.voter(&m, 2034, 'c', ip("9.9.9.9")), Ok(()));
        assert_eq!(s.voter(&m, 2030, 'c', ip("8.8.8.8")), Ok(()));
    }

    #[test]
    fn recents_purge_les_vieux_votants() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("purge"), &m);
        s.recents.lock().unwrap().insert((ip("1.1.1.1"), 2030), Instant::now() - COOLDOWN * 2);
        s.voter(&m, 2030, 'a', ip("2.2.2.2")).unwrap();
        assert!(!s.recents.lock().unwrap().contains_key(&(ip("1.1.1.1"), 2030)));
    }

    #[test]
    fn choix_invalide() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("invalide"), &m);
        assert_eq!(s.voter(&m, 2030, 'd', ip("1.1.1.1")), Err(ErreurVote::ChoixInvalide));
        assert_eq!(s.voter(&m, 2031, 'a', ip("1.1.1.1")), Err(ErreurVote::EtapeInconnue));
    }

    #[test]
    fn memoire_collective_moyenne() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("memoire"), &m);
        let f = s.vue_futur(&m);
        let toutes: Vec<f64> = f.etapes.iter().flat_map(|e| e.options.iter().map(|o| o.clarte)).collect();
        assert_eq!(toutes.len(), 15);
        assert!((f.memoire_collective - toutes.iter().sum::<f64>() / 15.0).abs() < 1e-9);
    }
}
