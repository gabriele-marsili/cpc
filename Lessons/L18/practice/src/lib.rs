//! L18 (25/11/2026) — RMQ come mattoncino: colored range queries in Θ(k); salti tra inversioni.
//!
//! Esercizi: sostituisci ogni todo!() con la tua implementazione.
//! Test: cargo test -p practice_l18   (un esercizio: cargo test -p practice_l18 e75)

#![allow(unused_variables)] // le tracce con todo!() non usano i parametri

#[cfg(test)]
mod util;

/// E74 — Array P delle occorrenze precedenti: P[p] = posizione precedente con lo stesso colore di
/// a[p], oppure -1. Esempio [2,1,1,2,2,2,1,3] -> [-1,-1,1,0,3,4,2,-1].
/// Obiettivo: Θ(n) atteso. Rust: `HashMap::insert` restituisce il valore VECCHIO (Option).
pub fn e74_previous_occurrences(a: &[i64]) -> Vec<i64> {
    todo!()
}

/// E75 — distinct(i, j) in Θ(k): costruisci P e una RMQ su P (una sparse table va benissimo);
/// `query` visita l'albero cartesiano di P[i..=j] "al volo": m = rmq(l, r); se P[m] >= i stop,
/// altrimenti riporta a[m] e scendi su [l, m-1] e [m+1, r]. Restituisci anche il numero di
/// chiamate (comprese quelle su intervalli vuoti): deve essere 2k + 1.
/// Rust: struct con `Vec<Vec<usize>>`, ricorsione con `&mut Vec` e `&mut usize`; attento agli
/// intervalli vuoti con usize (m = 0 → m - 1 va in underflow: usa i64 o controlla prima).
pub struct E75Distinct {
    // scegli tu i campi
}

impl E75Distinct {
    pub fn new(a: &[i64]) -> Self {
        todo!()
    }
    pub fn query(&self, i: usize, j: usize) -> (Vec<i64>, usize) {
        todo!()
    }
}

/// E76 — Salti tra inversioni (CF 2031D): da i si salta a j < i con a[j] > a[i] o a j > i con
/// a[j] < a[i]. Per ogni i, il massimo valore raggiungibile. Obiettivo: Θ(n).
/// Idea (note del prof): i gruppi sono intervalli; c'è un taglio dopo i se max(a[0..=i]) <= min(a[i+1..]).
/// Prova prima a convincerti perché "il più piccolo più a destra + max del prefisso" non basta.
pub fn e76_jumps(a: &[u64]) -> Vec<u64> {
    todo!()
}

/// E77 — [extra, collega L12] CONTARE (non elencare) i colori distinti di molte query, OFFLINE.
/// Ordina le query per fine j; scorrendo p = 0..n, tieni un 1 solo nell'ULTIMA occorrenza di ogni
/// colore vista finora (Fenwick tree: +1 in p, -1 in P[p]); la risposta di (i, j) è la somma su [i, j].
/// Obiettivo: Θ((n + q) log n). Rust: ordina indici con `sort_by_key`, Fenwick in un `Vec<i64>`.
pub fn e77_count_distinct_offline(a: &[i64], queries: &[(usize, usize)]) -> Vec<usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Rng;
    use std::collections::BTreeSet;

    const C: [i64; 8] = [2, 1, 1, 2, 2, 2, 1, 3];

    #[test]
    fn e74_example() {
        assert_eq!(e74_previous_occurrences(&C), vec![-1, -1, 1, 0, 3, 4, 2, -1]);
        assert_eq!(e74_previous_occurrences(&[]), Vec::<i64>::new());
    }

    #[test]
    fn e74_random() {
        let mut r = Rng(74);
        for n in 0..60 {
            let a: Vec<i64> = (0..n).map(|_| r.below(5) as i64).collect();
            let want: Vec<i64> = (0..n).map(|p| (0..p).rev().find(|&q| a[q] == a[p]).map_or(-1, |q| q as i64)).collect();
            assert_eq!(e74_previous_occurrences(&a), want, "a={a:?}");
        }
    }

    #[test]
    fn e75_example() {
        let d = E75Distinct::new(&C);
        let (v, calls) = d.query(3, 6);
        assert_eq!(v.iter().copied().collect::<BTreeSet<_>>(), BTreeSet::from([1, 2]));
        assert_eq!(v.len(), 2);
        assert_eq!(calls, 5);
    }

    #[test]
    fn e75_random() {
        let mut r = Rng(75);
        for n in 1..50 {
            let a: Vec<i64> = (0..n).map(|_| r.below(6) as i64).collect();
            let d = E75Distinct::new(&a);
            for i in 0..n {
                for j in i..n {
                    let (v, calls) = d.query(i, j);
                    let set: BTreeSet<i64> = v.iter().copied().collect();
                    assert_eq!(set.len(), v.len(), "colore ripetuto");
                    assert_eq!(set, a[i..=j].iter().copied().collect::<BTreeSet<_>>());
                    assert_eq!(calls, 2 * v.len() + 1, "le chiamate devono essere 2k + 1");
                }
            }
        }
    }

    fn jumps_brute(a: &[u64]) -> Vec<u64> {
        let n = a.len();
        (0..n).map(|s| {
            let mut seen = vec![false; n];
            let mut st = vec![s];
            seen[s] = true;
            let mut best = a[s];
            while let Some(x) = st.pop() {
                best = best.max(a[x]);
                for y in 0..n {
                    if !seen[y] && ((y < x && a[y] > a[x]) || (y > x && a[y] < a[x])) {
                        seen[y] = true;
                        st.push(y);
                    }
                }
            }
            best
        }).collect()
    }

    #[test]
    fn e76_example() {
        assert_eq!(e76_jumps(&[3, 5, 1, 8, 2, 10, 9, 12, 11]), vec![8, 8, 8, 8, 8, 10, 10, 12, 12]);
        assert_eq!(e76_jumps(&[3, 6, 1, 9, 4]), vec![9; 5]);
        assert_eq!(e76_jumps(&[5, 3, 9, 4]), vec![9; 4]);
    }

    #[test]
    fn e76_random() {
        let mut r = Rng(76);
        for n in 1..40 {
            for _ in 0..10 {
                let a: Vec<u64> = (0..n).map(|_| r.below(9) as u64).collect();
                assert_eq!(e76_jumps(&a), jumps_brute(&a), "a={a:?}");
            }
        }
    }

    #[test]
    fn e77_example() {
        let q = [(3, 6), (0, 7), (1, 2), (7, 7)];
        assert_eq!(e77_count_distinct_offline(&C, &q), vec![2, 3, 1, 1]);
    }

    #[test]
    fn e77_random() {
        let mut r = Rng(77);
        for n in 1..60 {
            let a: Vec<i64> = (0..n).map(|_| r.below(7) as i64).collect();
            let qs: Vec<(usize, usize)> = (0..30).map(|_| { let i = r.below(n); let j = i + r.below(n - i); (i, j) }).collect();
            let want: Vec<usize> = qs.iter().map(|&(i, j)| a[i..=j].iter().collect::<BTreeSet<_>>().len()).collect();
            assert_eq!(e77_count_distinct_offline(&a, &qs), want, "a={a:?}");
        }
    }
}
