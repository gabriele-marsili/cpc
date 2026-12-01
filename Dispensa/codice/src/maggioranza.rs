//! Cap. "Maggioranza e heavy hitters" (L5, L6).
use std::collections::HashMap;

// inizio:bm
/// Boyer-Moore (versione della lavagna, L5). Restituisce il candidato:
/// se esiste un elemento di maggioranza, è lui; altrimenti è un elemento qualsiasi.
pub fn boyer_moore(a: &[i64]) -> Option<i64> {
    let mut c = *a.first()?; // a vuoto -> None.  `?` su Option: se è None, esce subito
    let mut z = 1; // quanto "ci fidiamo" di c (NON è il numero di occorrenze)
    for &x in &a[1..] {
        if x == c {
            z += 1; // un voto in più per c
        } else {
            z -= 1; // x "uccide" un voto di c
            if z == 0 {
                c = x; // c non ha più voti: il nuovo candidato è x
                z = 1;
            }
        }
    }
    Some(c)
}
// fine:bm

// inizio:bm_verifica
/// Seconda passata: c è davvero di maggioranza? (serve se la maggioranza non è garantita)
pub fn maggioranza(a: &[i64]) -> Option<i64> {
    let c = boyer_moore(a)?;
    let occ = a.iter().filter(|&&x| x == c).count();
    if occ > a.len() / 2 { Some(c) } else { None }
}
// fine:bm_verifica

// inizio:bit
/// Maggioranza con inserimenti E cancellazioni (L6): un contatore di "uni" per bit.
pub struct MaggioranzaBit {
    uni: Vec<usize>, // uni[b] = quanti elementi hanno il bit b a 1
    n: usize,        // quanti elementi ci sono adesso
}

impl MaggioranzaBit {
    pub fn new(bit: usize) -> Self {
        MaggioranzaBit { uni: vec![0; bit], n: 0 }
    }
    pub fn insert(&mut self, x: u64) {
        self.n += 1;
        for b in 0..self.uni.len() {
            self.uni[b] += ((x >> b) & 1) as usize; // +1 solo se il bit b di x è 1
        }
    }
    pub fn delete(&mut self, x: u64) {
        // x deve essere presente
        self.n -= 1;
        for b in 0..self.uni.len() {
            self.uni[b] -= ((x >> b) & 1) as usize;
        }
    }
    /// Il bit b del candidato è 1 se gli uni sono più degli zeri in posizione b.
    pub fn candidato(&self) -> u64 {
        let mut c = 0u64;
        for b in 0..self.uni.len() {
            let zeri = self.n - self.uni[b];
            if self.uni[b] > zeri {
                c |= 1 << b; // accende il bit b
            }
        }
        c
    }
}
// fine:bit

// inizio:mg
/// Misra-Gries: restituisce al più T candidati. Ogni heavy hitter (>= n/T + 1
/// occorrenze) è tra loro; possono esserci falsi positivi.
pub fn misra_gries(a: &[i64], t: usize) -> HashMap<i64, usize> {
    let mut k: HashMap<i64, usize> = HashMap::new(); // elemento -> "vite"
    for &e in a {
        *k.entry(e).or_insert(0) += 1; // c'è: +1;  non c'è: inserisci con 0, poi +1
        if k.len() > t {
            // T+1 chiavi: togli una vita a tutti, elimina chi arriva a 0
            k.retain(|_, vite| {
                *vite -= 1;
                *vite > 0 // retain tiene solo le coppie per cui la closure dà true
            });
        }
    }
    k
}
// fine:mg

// inizio:hh
/// Seconda passata: tieni solo i candidati che sono davvero heavy hitter.
pub fn heavy_hitters(a: &[i64], t: usize) -> Vec<i64> {
    let soglia = a.len() / t + 1;
    let mut out: Vec<i64> = misra_gries(a, t)
        .into_keys()
        .filter(|c| a.iter().filter(|&&x| x == *c).count() >= soglia)
        .collect();
    out.sort();
    out
}
// fine:hh

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    const A: [i64; 9] = [5, 3, 1, 1, 2, 3, 1, 1, 1];

    fn brute_maj(a: &[i64]) -> Option<i64> {
        a.iter().copied().find(|v| a.iter().filter(|&&x| x == *v).count() > a.len() / 2)
    }

    #[test]
    fn esempi_lezione() {
        assert_eq!(boyer_moore(&A), Some(1));
        assert_eq!(maggioranza(&[1, 2, 3]), None);
        let mut m = MaggioranzaBit::new(3);
        for &x in &A {
            m.insert(x as u64);
        }
        assert_eq!(m.candidato(), 1);
        for _ in 0..5 {
            m.delete(1);
        }
        assert_eq!(m.candidato(), 3);
        let mut k: Vec<_> = misra_gries(&A, 3).into_iter().collect();
        k.sort();
        assert_eq!(k, vec![(1, 4), (3, 1)]);
        assert_eq!(heavy_hitters(&A, 3), vec![1]);
    }

    #[test]
    fn random_contro_forza_bruta() {
        let mut r = Rng(7);
        for _ in 0..20000 {
            let n = 1 + r.below(15) as usize;
            let a: Vec<i64> = (0..n).map(|_| r.below(4) as i64).collect();
            assert_eq!(maggioranza(&a), brute_maj(&a), "{a:?}");
            if let Some(m) = brute_maj(&a) {
                let mut s = MaggioranzaBit::new(3);
                for &x in &a {
                    s.insert(x as u64);
                }
                assert_eq!(s.candidato(), m as u64);
            }
            let t = 1 + r.below(4) as usize;
            let mut b: Vec<i64> =
                (0..4).filter(|&v| a.iter().filter(|&&x| x == v).count() >= n / t + 1).collect();
            b.sort();
            assert_eq!(heavy_hitters(&a, t), b);
            assert!(misra_gries(&a, t).len() <= t);
        }
    }

    #[test]
    #[ignore]
    fn stampa_tracce() {
        let (mut c, mut z) = (A[0], 1);
        println!("BM: x={} c={} z={}", A[0], c, z);
        for &x in &A[1..] {
            if x == c { z += 1 } else { z -= 1; if z == 0 { c = x; z = 1 } }
            println!("BM: x={x} c={c} z={z}");
        }
    }
}

#[cfg(test)]
mod esaustivo {
    use super::*;
    #[test]
    fn tutti_gli_array_fino_a_13() {
        for n in 1..=13usize {
            for k in [2u64, 3] {
                let tot = k.pow(n as u32);
                for code in 0..tot {
                    let mut c = code;
                    let a: Vec<i64> = (0..n).map(|_| { let d = c % k; c /= k; d as i64 }).collect();
                    let brute = a.iter().copied().find(|v| a.iter().filter(|&&x| x == *v).count() > n / 2);
                    assert_eq!(maggioranza(&a), brute, "{a:?}");
                }
            }
        }
    }
}
