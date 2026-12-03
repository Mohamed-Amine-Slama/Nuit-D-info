const BLOCS: [char; 4] = ['░', '▒', '▓', '█'];

/// FNV-1a 64 bits: stable across platforms and versions, unlike std's hasher.
pub fn fnv1a(octets: &[u8]) -> u64 {
    octets.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ *b as u64).wrapping_mul(0x0000_0100_0000_01b3))
}

/// Fixed fading: the same letters disappear on the web and in the terminal, and come back for good as clarity rises.
pub fn efface(id: &str, texte: &str, clarte: f64) -> String {
    let clarte = clarte.clamp(0.0, 1.0);
    texte
        .chars()
        .enumerate()
        .map(|(i, c)| {
            if !c.is_alphanumeric() {
                return c;
            }
            let mut octets = id.as_bytes().to_vec();
            octets.extend_from_slice(&(i as u32).to_le_bytes());
            let h = fnv1a(&octets);
            if ((h % 10_000) as f64 / 10_000.0) < clarte { c } else { BLOCS[((h >> 32) % 4) as usize] }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const _BLOCS_TEST: [char; 4] = ['░', '▒', '▓', '█'];

    #[test]
    fn clarte_1_garde_tout() {
        assert_eq!(efface("x", "Fusion 2034, enfin.", 1.0), "Fusion 2034, enfin.");
    }

    #[test]
    fn deterministe() {
        assert_eq!(efface("fusion-2038", "Une étoile en bouteille", 0.4), efface("fusion-2038", "Une étoile en bouteille", 0.4));
    }

    #[test]
    fn ponctuation_et_espaces_gardes() {
        let src = "Une étoile, enfin. Oui !";
        let out = efface("x", src, 0.0);
        for (a, b) in src.chars().zip(out.chars()) {
            if a.is_alphanumeric() { assert!(BLOCS.contains(&b), "{a} -> {b}"); } else { assert_eq!(a, b); }
        }
    }

    #[test]
    fn monotone() {
        let src = "La première centrale à fusion raccordée au réseau allume ses premières ampoules.";
        let bas = efface("f", src, 0.4);
        let haut = efface("f", src, 0.7);
        for ((s, b), h) in src.chars().zip(bas.chars()).zip(haut.chars()) {
            if b == s { assert_eq!(h, s); }
        }
    }

    #[test]
    fn meme_nombre_de_chars() {
        let src = "Écouter la nature : enregistrer les sons autour de soi";
        assert_eq!(efface("y", src, 0.3).chars().count(), src.chars().count());
    }

    #[test]
    fn environ_proportionnel() {
        let src = "a".repeat(1000);
        let gardes = efface("z", &src, 0.3).chars().filter(|c| *c == 'a').count();
        assert!((200..=400).contains(&gardes), "{gardes}");
    }
}
