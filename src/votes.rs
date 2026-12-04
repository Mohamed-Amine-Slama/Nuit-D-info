use crate::efface::{efface, fnv1a};
use crate::musee::{Aile, Musee};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const COOLDOWN: Duration = Duration::from_secs(3);
pub const PLANCHER: f64 = 0.15;
/// A vote weighs half as much after 6 h: the museum forgets, so a juror coming days later finds it as fresh
/// as the first one did, and every vote moves the result by the same amount.
pub const DEMI_VIE: f64 = 6.0 * 3600.0;
const JOURNAL: usize = 8;
/// Weights this close count as a tie. A fresh vote has already faded a little when it is shown, and with 0.05 a vote
/// that ties the leader stays sharp for about 25 min (0.5^(25 min / 6 h) = 0.95): time enough to check it on the site.
const EGALITE: f64 = 0.05;

/// The real votes of one option, decayed to `maj` (unix seconds). The starting votes (`graine`) never decay.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
struct Memoire {
    poids: f64,
    maj: f64,
}

impl Memoire {
    fn a(self, t: f64) -> f64 {
        self.poids * 0.5f64.powf((t - self.maj).max(0.0) / DEMI_VIE)
    }
}

// shortcut: votes live in memory + one JSON file, so a single server instance only; move to SQLite/Postgres for replicas.
pub struct VoteStore {
    memoires: Mutex<HashMap<String, Memoire>>,
    recents: Mutex<HashMap<(IpAddr, u16), Instant>>,
    journal: Mutex<VecDeque<VoteRecent>>,
    path: PathBuf,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErreurVote {
    EtapeInconnue,
    ChoixInvalide,
    TropRapide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Terminal,
    Site,
}

#[derive(Debug, Clone, Serialize)]
pub struct VoteRecent {
    pub annee: u16,
    pub lettre: char,
    pub titre: String,
    pub source: Source,
    pub il_y_a_s: u64,
    #[serde(skip)]
    quand: f64,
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
    pub derniers_votes: Vec<VoteRecent>,
}

/// "a", " A ", "b\n" → Some('a'|'b'); anything that is not a single letter → None.
pub fn lettre_choix(s: &str) -> Option<char> {
    let mut it = s.trim().chars();
    let c = it.next()?.to_ascii_lowercase();
    it.next().is_none().then_some(c)
}

/// Starting votes, 2 to 5: enough for the museum to look visited, few enough that one vote can make a future sharp.
fn graine(id: &str) -> u32 {
    2 + (fnv1a(id.as_bytes()) % 4) as u32
}

fn maintenant() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

impl VoteStore {
    /// An unreadable file (or the old count-per-option format) starts again from the starting votes.
    pub fn ouvrir(path: PathBuf) -> VoteStore {
        let memoires: HashMap<String, Memoire> =
            std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let store = VoteStore {
            memoires: Mutex::new(HashMap::new()),
            recents: Mutex::new(HashMap::new()),
            journal: Mutex::new(VecDeque::new()),
            path,
        };
        if let Err(e) = store.sauver(&memoires) {
            eprintln!("votes : écriture impossible ({e})");
        }
        *store.memoires.lock().unwrap() = memoires;
        store
    }

    fn sauver(&self, memoires: &HashMap<String, Memoire>) -> std::io::Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec(memoires)?)?;
        std::fs::rename(tmp, &self.path)
    }

    pub fn voter(&self, musee: &Musee, annee: u16, lettre: char, ip: IpAddr, source: Source) -> Result<(), ErreurVote> {
        let etape = musee.etape(annee).ok_or(ErreurVote::EtapeInconnue)?;
        let option = etape.options.iter().find(|o| o.lettre == lettre).ok_or(ErreurVote::ChoixInvalide)?;
        let mut recents = self.recents.lock().unwrap();
        recents.retain(|_, t| t.elapsed() < COOLDOWN);
        if recents.get(&(ip, annee)).is_some_and(|t| t.elapsed() < COOLDOWN) {
            return Err(ErreurVote::TropRapide);
        }
        let t = maintenant();
        let mut memoires = self.memoires.lock().unwrap();
        let m = memoires.entry(option.id.clone()).or_default();
        *m = Memoire { poids: m.a(t) + 1.0, maj: t };
        if let Err(e) = self.sauver(&memoires) {
            eprintln!("votes : écriture impossible ({e})");
        }
        recents.insert((ip, annee), Instant::now());
        let mut journal = self.journal.lock().unwrap();
        journal.push_front(VoteRecent { annee, lettre, titre: option.titre.clone(), source, il_y_a_s: 0, quand: t });
        journal.truncate(JOURNAL);
        Ok(())
    }

    fn poids(&self, id: &str, t: f64) -> f64 {
        graine(id) as f64 + self.memoires.lock().unwrap().get(id).map_or(0.0, |m| m.a(t))
    }

    pub fn votes(&self, id: &str) -> u32 {
        self.poids(id, maintenant()).round() as u32
    }

    /// Test helper: sets the option's weight to exactly `n` votes (dated in the future, so it never fades).
    #[cfg(test)]
    pub(crate) fn definir(&self, id: &str, n: u32) {
        let m = Memoire { poids: n as f64 - graine(id) as f64, maj: f64::MAX };
        self.memoires.lock().unwrap().insert(id.to_string(), m);
    }

    /// The collective view: only the leading future shows its chemin.
    pub fn vue_etape(&self, musee: &Musee, annee: u16) -> Option<EtapeVue> {
        self.vue(musee, annee, None)
    }

    /// What the voter gets back: the collective view, plus the chemin of the future they just chose.
    pub fn vue_apres_vote(&self, musee: &Musee, annee: u16, lettre: char) -> Option<EtapeVue> {
        self.vue(musee, annee, Some(lettre))
    }

    fn vue(&self, musee: &Musee, annee: u16, revele: Option<char>) -> Option<EtapeVue> {
        let etape = musee.etape(annee)?;
        let t = maintenant();
        let poids: Vec<f64> = etape.options.iter().map(|o| self.poids(&o.id, t)).collect();
        let max = poids.iter().copied().fold(0.0, f64::max);
        let total: f64 = poids.iter().sum();
        let options = etape
            .options
            .iter()
            .zip(poids)
            .map(|(o, w)| {
                let meneur = w >= max - EGALITE;
                let clarte = if meneur { 1.0 } else { (w / max).max(PLANCHER) };
                OptionVue {
                    id: o.id.clone(),
                    annee,
                    lettre: o.lettre,
                    aile: o.aile,
                    titre: o.titre.clone(),
                    texte_efface: efface(&o.id, &o.texte, clarte),
                    votes: w.round() as u32,
                    part: if total <= 0.0 { 1.0 / 3.0 } else { w / total },
                    clarte,
                    chemin: (meneur || revele == Some(o.lettre)).then(|| o.chemin.clone()),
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
        let t = maintenant();
        let derniers_votes = self
            .journal
            .lock()
            .unwrap()
            .iter()
            .map(|v| VoteRecent {
                // the title in the reader's language, whatever language the voter used
                titre: musee.etape(v.annee).and_then(|e| e.options.iter().find(|o| o.lettre == v.lettre)).map_or_else(|| v.titre.clone(), |o| o.titre.clone()),
                il_y_a_s: (t - v.quand).max(0.0) as u64,
                ..v.clone()
            })
            .collect();
        FuturVue { memoire_collective, etapes, derniers_votes }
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
        let s = VoteStore::ouvrir(p.clone());
        for e in &m.futur {
            for o in &e.options {
                assert!((2..=5).contains(&s.votes(&o.id)), "{}", o.id);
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
        let s = VoteStore::ouvrir(p);
        assert!(s.votes(&m.futur[0].options[0].id) >= 2);
    }

    #[test]
    fn vote_incremente_et_persiste() {
        let m = musee();
        let p = chemin_tmp("persiste");
        let id = m.futur[0].options[0].id.clone();
        let avant = VoteStore::ouvrir(p.clone()).votes(&id);
        VoteStore::ouvrir(p.clone()).voter(&m, 2031, 'a', ip("1.2.3.4"), Source::Terminal).unwrap();
        assert_eq!(VoteStore::ouvrir(p).votes(&id), avant + 1);
    }

    #[test]
    fn meneur_clarte_1_et_chemin() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("meneur"));
        s.definir("apprendre-en-ligne-2031", 50);
        s.definir("secret-memoire-2031", 10);
        s.definir("ecole-du-monde-2031", 5);
        let v = s.vue_etape(&m, 2031).unwrap();
        assert_eq!(v.options[0].clarte, 1.0);
        assert!(v.options[0].chemin.is_some());
        assert!(v.options[1].chemin.is_none() && v.options[2].chemin.is_none());
        assert!((v.options[1].clarte - 0.2).abs() < 1e-9);
    }

    #[test]
    fn plancher_0_15() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("plancher"));
        s.definir("apprendre-en-ligne-2031", 100);
        s.definir("secret-memoire-2031", 1);
        assert_eq!(s.vue_etape(&m, 2031).unwrap().options[1].clarte, 0.15);
    }

    #[test]
    fn parts_somme_1() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("parts"));
        let somme: f64 = s.vue_etape(&m, 2041).unwrap().options.iter().map(|o| o.part).sum();
        assert!((somme - 1.0).abs() < 1e-9);
    }

    #[test]
    fn trop_rapide() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("rapide"));
        s.voter(&m, 2031, 'b', ip("9.9.9.9"), Source::Terminal).unwrap();
        assert_eq!(s.voter(&m, 2031, 'c', ip("9.9.9.9"), Source::Terminal), Err(ErreurVote::TropRapide));
        assert_eq!(s.voter(&m, 2036, 'c', ip("9.9.9.9"), Source::Terminal), Ok(()));
        assert_eq!(s.voter(&m, 2031, 'c', ip("8.8.8.8"), Source::Terminal), Ok(()));
    }

    #[test]
    fn recents_purge_les_vieux_votants() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("purge"));
        s.recents.lock().unwrap().insert((ip("1.1.1.1"), 2031), Instant::now() - COOLDOWN * 2);
        s.voter(&m, 2031, 'a', ip("2.2.2.2"), Source::Terminal).unwrap();
        assert!(!s.recents.lock().unwrap().contains_key(&(ip("1.1.1.1"), 2031)));
    }

    #[test]
    fn choix_invalide() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("invalide"));
        assert_eq!(s.voter(&m, 2031, 'd', ip("1.1.1.1"), Source::Terminal), Err(ErreurVote::ChoixInvalide));
        assert_eq!(s.voter(&m, 2030, 'a', ip("1.1.1.1"), Source::Terminal), Err(ErreurVote::EtapeInconnue));
    }

    #[test]
    fn memoire_collective_moyenne() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("memoire"));
        let f = s.vue_futur(&m);
        let toutes: Vec<f64> = f.etapes.iter().flat_map(|e| e.options.iter().map(|o| o.clarte)).collect();
        assert_eq!(toutes.len(), 12);
        assert!((f.memoire_collective - toutes.iter().sum::<f64>() / 12.0).abs() < 1e-9);
    }

    #[test]
    fn un_vote_s_efface_de_moitie_en_6_h() {
        let s = VoteStore::ouvrir(chemin_tmp("demi-vie"));
        let id = "graphene-eau-2036";
        s.memoires.lock().unwrap().insert(id.to_string(), Memoire { poids: 2.0, maj: maintenant() - DEMI_VIE });
        assert!((s.poids(id, maintenant()) - (graine(id) as f64 + 1.0)).abs() < 1e-3);
    }

    #[test]
    fn ancien_format_repart_des_graines() {
        let p = chemin_tmp("ancien");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, r#"{"graphene-eau-2036": 40}"#).unwrap();
        let s = VoteStore::ouvrir(p);
        assert_eq!(s.votes("graphene-eau-2036"), graine("graphene-eau-2036"));
    }

    #[test]
    fn journal_garde_les_8_derniers_du_plus_recent() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("journal"));
        for i in 0..10 {
            s.voter(&m, 2031, 'a', ip(&format!("10.0.0.{i}")), Source::Terminal).unwrap();
        }
        s.voter(&m, 2046, 'b', ip("10.0.1.1"), Source::Site).unwrap();
        let j = s.vue_futur(&m).derniers_votes;
        assert_eq!(j.len(), 8);
        assert_eq!((j[0].annee, j[0].lettre, j[0].source), (2046, 'b', Source::Site));
        assert_eq!(j[0].titre, "La thérapie génique qui guérit tout");
        assert_eq!(j[1].source, Source::Terminal);
    }

    #[test]
    fn apres_vote_le_chemin_choisi_est_revele() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("revele"));
        s.definir("apprendre-en-ligne-2031", 50);
        s.definir("secret-memoire-2031", 10);
        s.definir("ecole-du-monde-2031", 5);
        let v = s.vue_apres_vote(&m, 2031, 'c').unwrap();
        assert!(v.options[0].chemin.is_some() && v.options[2].chemin.is_some());
        assert!(v.options[1].chemin.is_none());
        assert!(s.vue_etape(&m, 2031).unwrap().options[2].chemin.is_none(), "la vue collective ne change pas");
    }

    #[test]
    fn un_vote_qui_rejoint_le_meneur_le_rend_net() {
        let m = musee();
        let s = VoteStore::ouvrir(chemin_tmp("egalite"));
        s.definir("organes-imprimes-2046", 4);
        s.definir("traitement-genetique-2046", 4);
        s.definir("hopitaux-flottants-2046", 3);
        s.voter(&m, 2046, 'c', ip("5.5.5.5"), Source::Terminal).unwrap();
        let c = &s.vue_etape(&m, 2046).unwrap().options[2];
        assert_eq!(c.clarte, 1.0, "à égalité avec le meneur, le souvenir est net");
        assert!(c.chemin.is_some());
    }
}
