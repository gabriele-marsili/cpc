//! Cap. 8 "Sweep line" (L7, L8).
use std::collections::BTreeSet;

// inizio:overlap
/// Massimo numero di intervalli chiusi [s, e] sovrapposti in un punto. Theta(n log n).
pub fn max_sovrapposti(iv: &[(i64, i64)]) -> usize {
    let mut eventi: Vec<(i64, u8)> = Vec::new();
    for &(s, e) in iv {
        eventi.push((s, 0)); // 0 = inizio
        eventi.push((e, 1)); // 1 = fine: a parità di coordinata gli inizi vengono prima
    }
    eventi.sort(); // ordina per coordinata, poi per tipo
    let (mut attivi, mut best) = (0usize, 0usize);
    for (_, tipo) in eventi {
        if tipo == 0 {
            attivi += 1; // la linea entra in un intervallo
            best = best.max(attivi);
        } else {
            attivi -= 1; // la linea esce da un intervallo
        }
    }
    best
}
// fine:overlap

// inizio:parentesi
/// La stessa cosa con le parentesi: profondità massima di una sequenza bilanciata.
pub fn profondita_massima(s: &str) -> usize {
    let (mut d, mut best) = (0usize, 0usize);
    for ch in s.chars() {
        match ch {
            '(' => { d += 1; best = best.max(d); }
            ')' => d -= 1,
            _ => {}
        }
    }
    best
}
// fine:parentesi

// inizio:closest
fn dist2(p: (i64, i64), q: (i64, i64)) -> i64 {
    (p.0 - q.0).pow(2) + (p.1 - q.1).pow(2) // distanza AL QUADRATO: niente radici, niente float
}

/// Closest pair of points con sweep line. Restituisce la distanza minima al quadrato.
pub fn closest_pair(punti: &[(i64, i64)]) -> Option<i64> {
    if punti.len() < 2 {
        return None;
    }
    let mut p = punti.to_vec();
    p.sort(); // per x (e poi per y)
    let mut best = dist2(p[0], p[1]); // delta^2
    // BST ordinato per y con i punti già visti e non ancora "inutili": (y, x)
    let mut attivi: BTreeSet<(i64, i64)> = BTreeSet::new();
    let mut sinistra = 0; // i punti p[sinistra..i] sono quelli in `attivi`
    for i in 0..p.len() {
        let (x, y) = p[i];
        let delta = best.isqrt() + 1; // intero > sqrt(best): basta per i confronti
        // i punti con x' < x - delta sono inutili per sempre: li tolgo (ognuno una volta sola)
        while p[sinistra].0 < x - delta {
            attivi.remove(&(p[sinistra].1, p[sinistra].0));
            sinistra += 1;
        }
        // l'"oracolo": i punti con y' in [y - delta, y + delta] (al più una manciata)
        for &(y2, x2) in attivi.range((y - delta, i64::MIN)..=(y + delta, i64::MAX)) {
            best = best.min(dist2((x, y), (x2, y2)));
        }
        attivi.insert((y, x));
    }
    Some(best)
}
// fine:closest

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    #[test]
    fn random() {
        assert_eq!(max_sovrapposti(&[(1, 3), (3, 5)]), 2);
        assert_eq!(profondita_massima("((((  )(  )))  ()()()() )"), 4);
        let mut r = Rng(5);
        for _ in 0..2000 {
            let n = 1 + r.below(8) as usize;
            let iv: Vec<(i64, i64)> = (0..n)
                .map(|_| { let s = r.below(10) as i64; (s, s + r.below(6) as i64) })
                .collect();
            let brute = (0..20).map(|x| iv.iter().filter(|&&(s, e)| s <= x && x <= e).count()).max().unwrap();
            assert_eq!(max_sovrapposti(&iv), brute);
            let m = 2 + r.below(30) as usize;
            let pts: Vec<(i64, i64)> = (0..m).map(|_| (r.below(40) as i64 - 20, r.below(40) as i64 - 20)).collect();
            let mut b = i64::MAX;
            for i in 0..m { for j in i + 1..m { b = b.min(dist2(pts[i], pts[j])); } }
            assert_eq!(closest_pair(&pts), Some(b));
        }
        // caso avversario della lezione: tutti con la stessa x
        let pts: Vec<(i64, i64)> = (0..2000).map(|i| (7, i * 3)).collect();
        assert_eq!(closest_pair(&pts), Some(9));
    }
}
