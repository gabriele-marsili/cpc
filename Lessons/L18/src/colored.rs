//! [claude] Colored range queries: le soluzioni discusse a L18, per confrontarle.
//! distinct(i, j) = i colori distinti di a[i..=j]; k = quanti sono.
//!
//! - `brute`: scansione, Θ(j - i + 1).
//! - `SetSegTree`: segment tree con in ogni nodo l'insieme ORDINATO dei suoi colori (la "regola d'oro":
//!   salva la risposta nel nodo). Query = unione dei ≤ 2 log n nodi canonici: O(k log n) (un colore
//!   può stare in tutti i nodi canonici). Spazio Θ(n log n): ogni posizione sta in log n + 1 nodi.
//! - `distinct_counting`: la soluzione del prof (P + RMQ ricorsivo) che conta anche le chiamate, per
//!   verificare la frase della lezione "al più 3k nodi visitati" (k interni + ≤ 2k foglie, +1 se k = 0).

use crate::prof_blog::{previous_occurrences, SparseTable};
use std::collections::BTreeSet;

pub fn brute(a: &[i64], i: usize, j: usize) -> BTreeSet<i64> {
    a[i..=j].iter().copied().collect()
}

/// Segment tree "bottom-up" su una potenza di 2: nodo 1 = radice, foglie in [size, 2 size).
pub struct SetSegTree {
    size: usize,
    sets: Vec<Vec<i64>>, // insiemi ordinati, senza ripetizioni
}

fn merge(x: &[i64], y: &[i64]) -> Vec<i64> {
    let (mut p, mut q, mut out) = (0, 0, Vec::with_capacity(x.len() + y.len()));
    while p < x.len() || q < y.len() {
        let v = if q == y.len() || (p < x.len() && x[p] <= y[q]) { p += 1; x[p - 1] } else { q += 1; y[q - 1] };
        if out.last() != Some(&v) {
            out.push(v);
        }
    }
    out
}

impl SetSegTree {
    pub fn new(a: &[i64]) -> Self {
        let size = a.len().next_power_of_two().max(1);
        let mut sets = vec![Vec::new(); 2 * size];
        for (p, &c) in a.iter().enumerate() {
            sets[size + p] = vec![c];
        }
        for v in (1..size).rev() {
            sets[v] = merge(&sets[2 * v], &sets[2 * v + 1]);
        }
        SetSegTree { size, sets }
    }

    /// Somma delle dimensioni degli insiemi = spazio usato (in colori memorizzati).
    pub fn stored(&self) -> usize {
        self.sets.iter().map(|s| s.len()).sum()
    }

    /// Unione degli insiemi dei nodi canonici di [i, j]. Restituisce anche quanti colori ha
    /// "toccato" (con ripetizioni): è questo il costo O(k log n).
    pub fn distinct(&self, i: usize, j: usize) -> (Vec<i64>, usize) {
        let (mut l, mut r) = (i + self.size, j + self.size + 1);
        let mut acc: Vec<i64> = Vec::new();
        let mut touched = 0;
        while l < r {
            if l & 1 == 1 {
                touched += self.sets[l].len();
                acc = merge(&acc, &self.sets[l]);
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                touched += self.sets[r].len();
                acc = merge(&acc, &self.sets[r]);
            }
            l >>= 1;
            r >>= 1;
        }
        (acc, touched)
    }
}

/// Come `prof_blog::distinct`, ma conta le chiamate ricorsive (nodi dell'albero cartesiano di P[i..=j]
/// visitati "al volo", più le chiamate su intervalli vuoti).
pub fn distinct_counting(a: &[i64], prev: &[i64], st: &SparseTable, i: usize, j: usize) -> (Vec<i64>, usize) {
    fn go(a: &[i64], prev: &[i64], st: &SparseTable, i: i64, l: i64, r: i64, out: &mut Vec<i64>, calls: &mut usize) {
        *calls += 1;
        if l > r {
            return;
        }
        let m = st.rmq(l as usize, r as usize);
        if prev[m] >= i {
            return;
        }
        out.push(a[m]);
        go(a, prev, st, i, l, m as i64 - 1, out, calls);
        go(a, prev, st, i, m as i64 + 1, r, out, calls);
    }
    let (mut out, mut calls) = (Vec::new(), 0);
    go(a, prev, st, i as i64, i as i64, j as i64, &mut out, &mut calls);
    (out, calls)
}

/// Comodità: tutto insieme.
pub fn build(a: &[i64]) -> Vec<i64> {
    previous_occurrences(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: [i64; 8] = [2, 1, 1, 2, 2, 2, 1, 3];

    #[test]
    fn segtree_of_sets_board_example() {
        // lavagna 22:20: radice {1,2,3}, figlio destro {1,2,3}, poi {2} e {1,3}
        let t = SetSegTree::new(&C);
        assert_eq!(t.sets[1], vec![1, 2, 3]);
        assert_eq!(t.sets[3], vec![1, 2, 3]); // [4,7]
        assert_eq!(t.sets[6], vec![2]); // [4,5]
        assert_eq!(t.sets[7], vec![1, 3]); // [6,7]
        // note del prof: distinct(3,6) usa [3,3], [4,5], [6,6] con {2}, {2}, {1}
        let (d, touched) = t.distinct(3, 6);
        assert_eq!(d, vec![1, 2]);
        assert_eq!(touched, 3); // il 2 è "toccato" due volte
    }

    #[test]
    fn page_example_two_internal_three_leaves() {
        let prev = previous_occurrences(&C);
        let st = SparseTable::new(&prev);
        let (d, calls) = distinct_counting(&C, &prev, &st, 3, 6);
        assert_eq!(d.len(), 2);
        assert_eq!(calls, 5); // 2 nodi interni + 3 foglie
    }

    #[test]
    fn calls_at_most_2k_plus_1_and_segtree_correct() {
        let mut s = 4242u64;
        for n in 1..64 {
            let a: Vec<i64> = (0..n).map(|_| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s % 5) as i64 }).collect();
            let prev = build(&a);
            let st = SparseTable::new(&prev);
            let t = SetSegTree::new(&a);
            for i in 0..n {
                for j in i..n {
                    let want = brute(&a, i, j);
                    let (d, calls) = distinct_counting(&a, &prev, &st, i, j);
                    let k = d.len();
                    assert_eq!(d.into_iter().collect::<BTreeSet<_>>(), want);
                    assert_eq!(calls, 2 * k + 1, "albero binario pieno: foglie = interni + 1");
                    let (ds, _) = t.distinct(i, j);
                    assert_eq!(ds.into_iter().collect::<BTreeSet<_>>(), want);
                }
            }
        }
    }

    #[test]
    fn segtree_space_is_n_log_n_with_all_distinct() {
        // tutti colori diversi: ogni posizione sta in log n + 1 nodi
        let n = 1 << 10;
        let a: Vec<i64> = (0..n as i64).collect();
        let t = SetSegTree::new(&a);
        assert_eq!(t.stored(), n * (10 + 1));
    }
}
