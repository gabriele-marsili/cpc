//! Cap. 7 "Two pointers" (L7).
use std::collections::HashMap;

// inizio:coppia
/// Riscaldamento [extra]: in un array ORDINATO, due posizioni i < j con a[i] + a[j] = target.
pub fn coppia_con_somma(a: &[i64], target: i64) -> Option<(usize, usize)> {
    if a.is_empty() {
        return None;
    }
    let (mut i, mut j) = (0, a.len() - 1);
    while i < j {
        let s = a[i] + a[j];
        if s == target {
            return Some((i, j));
        } else if s < target {
            i += 1; // a[i] con il più grande rimasto non basta: a[i] è inutile
        } else {
            j -= 1; // a[j] con il più piccolo rimasto è troppo: a[j] è inutile
        }
    }
    None
}
// fine:coppia

// inizio:kgood
/// Longest k-good segment (CF 616D, mandatory): la finestra [l, r] più lunga con al più
/// k valori distinti. Restituisce (l, r), 0-based, estremi inclusi. Theta(n) atteso.
pub fn longest_k_good(a: &[i64], k: usize) -> (usize, usize) {
    let mut freq: HashMap<i64, usize> = HashMap::new(); // valore -> occorrenze nella finestra
    let mut l = 0;
    let mut best = (0, 0);
    for r in 0..a.len() {
        *freq.entry(a[r]).or_insert(0) += 1; // a[r] entra nella finestra
        while freq.len() > k {
            // troppi distinti: a[l] esce
            let c = freq.get_mut(&a[l]).unwrap();
            *c -= 1;
            if *c == 0 {
                freq.remove(&a[l]); // altrimenti freq.len() conterebbe un valore assente
            }
            l += 1;
        }
        // ora [l, r] è la finestra k-good più lunga che finisce in r
        if r - l > best.1 - best.0 {
            best = (l, r);
        }
    }
    best
}
// fine:kgood

// inizio:kgood_bs
/// Alternativa (studente): binary search sulla LUNGHEZZA. Theta(n log n).
pub fn k_good_bs(a: &[i64], k: usize) -> usize {
    // pred(len) = "esiste una finestra lunga len con al più k distinti?": T..T F..F
    let esiste = |len: u64| -> bool {
        let len = len as usize;
        let mut freq: HashMap<i64, usize> = HashMap::new();
        for r in 0..a.len() {
            *freq.entry(a[r]).or_insert(0) += 1;
            if r >= len {
                // la finestra scorre: esce a[r - len]
                let c = freq.get_mut(&a[r - len]).unwrap();
                *c -= 1;
                if *c == 0 {
                    freq.remove(&a[r - len]);
                }
            }
            if r + 1 >= len && freq.len() <= k {
                return true; // uscita anticipata alla prima finestra buona
            }
        }
        false
    };
    crate::ricerca_binaria::ultimo_vero(1, a.len() as u64 + 1, esiste).unwrap_or(0) as usize
}
// fine:kgood_bs

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    fn distinti(s: &[i64]) -> usize {
        let mut v = s.to_vec();
        v.sort();
        v.dedup();
        v.len()
    }
    #[test]
    fn esempi_e_random() {
        let a = [1, 1, 2, 3, 3, 4, 4, 7, 3, 2, 3];
        assert_eq!(longest_k_good(&a, 3), (3, 8));
        assert_eq!(k_good_bs(&a, 3), 6);
        assert_eq!(coppia_con_somma(&[1, 3, 4, 6, 8, 11], 10), Some((2, 3)));
        let mut r = Rng(11);
        for _ in 0..3000 {
            let n = 1 + r.below(12) as usize;
            let a: Vec<i64> = (0..n).map(|_| r.below(5) as i64).collect();
            let k = 1 + r.below(4) as usize;
            let mut best = 0;
            for i in 0..n {
                for j in i..n {
                    if distinti(&a[i..=j]) <= k {
                        best = best.max(j - i + 1);
                    }
                }
            }
            let (l, rr) = longest_k_good(&a, k);
            assert_eq!(rr - l + 1, best);
            assert!(distinti(&a[l..=rr]) <= k);
            assert_eq!(k_good_bs(&a, k), best);
            let mut s = a.clone();
            s.sort();
            let t = r.below(10) as i64;
            let brute = (0..n).any(|i| (i + 1..n).any(|j| s[i] + s[j] == t));
            assert_eq!(coppia_con_somma(&s, t).is_some(), brute);
        }
    }
}
