//! L17 (23/11/2026) — RMQ statico: alberi succinti (LOUDS, 2 bit per nodo), albero cartesiano,
//! Solution #4 (tabelle per forma), colored range query.
//!
//! Esercizi: sostituisci ogni todo!() con la tua implementazione.
//! Test: cargo test -p practice_l17   (un esercizio: cargo test -p practice_l17 e70)

#![allow(unused_variables)] // le tracce con todo!() non usano i parametri

#[cfg(test)]
mod util;

/// E69 — LOUDS. Codifica la forma di un albero ordinato (`children[v]` = figli di v da sinistra
/// a destra, radice 0) visitandolo PER LIVELLI e scrivendo il grado d di ogni nodo in unario come
/// d volte `false` seguite da un `true` (convenzione della lezione: 1 = 0 figli, 01 = 1, 001 = 2).
/// Poi decodifica: i nodi del risultato vanno numerati in ordine BFS.
/// Obiettivo: Θ(n) e 2n − 1 bit. Rust: `VecDeque` come coda, `Vec<bool>`.
pub fn e69_louds_encode(children: &[Vec<usize>]) -> Vec<bool> {
    todo!()
}

pub fn e69_louds_decode(bits: &[bool]) -> Vec<Vec<usize>> {
    todo!()
}

/// E70 — Albero cartesiano in Θ(n) con uno stack. Restituisci (radice, left, right) dove i nodi
/// sono le posizioni dell'array; radice = minimo PIÙ A SINISTRA (attenzione ai pareggi!).
/// Suggerimento: lo stack contiene il ramo destro dell'albero dei primi x elementi.
/// Rust: `Vec` come stack, `while let Some(&t) = st.last()`.
pub fn e70_cartesian(a: &[i64]) -> (Option<usize>, Vec<Option<usize>>, Vec<Option<usize>>) {
    todo!()
}

/// E71 — Solution #4 "giocattolo": blocchi di `b` elementi; per ogni blocco calcola un codice
/// della FORMA del suo albero cartesiano (u64) e, per ogni forma vista, una tabella b×b con le
/// risposte; sopra i blocchi una sparse table (o anche una scansione: qui conta la parte dentro
/// i blocchi). `rmq(i, j)` = posizione del minimo più a sinistra di a[i..=j].
/// Obiettivo: query O(1); il numero di tabelle è al più il numero di forme (Catalan C_b <= 4^b).
/// Rust: `HashMap<u64, Vec<u8>>`, `entry().or_insert_with`.
pub struct E71BlockRmq {
    // scegli tu i campi
}

impl E71BlockRmq {
    pub fn new(a: &[i64], b: usize) -> Self {
        todo!()
    }
    pub fn rmq(&self, i: usize, j: usize) -> usize {
        todo!()
    }
    /// numero di forme distinte (= tabelle) costruite
    pub fn shapes(&self) -> usize {
        todo!()
    }
}

/// E72 — Colored range query, versione "segment tree di insiemi" della lezione: ogni nodo
/// conserva l'insieme dei colori del suo intervallo; `distinct(i, j)` = unione degli insiemi dei
/// nodi canonici. Restituisci i colori ordinati e senza ripetizioni.
/// Obiettivo: O(k log n) per query, Θ(n log n) spazio nel caso peggiore (perché?).
/// Rust: `BTreeSet`/`HashSet`, `extend`.
pub fn e72_distinct_segtree(a: &[i64], queries: &[(usize, usize)]) -> Vec<Vec<i64>> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Rng;
    use std::collections::BTreeSet;

    fn brute(a: &[i64], i: usize, j: usize) -> usize {
        (i..=j).fold(i, |b, x| if a[x] < a[b] { x } else { b })
    }

    fn rand_tree(rng: &mut Rng, n: usize) -> Vec<Vec<usize>> {
        // numerazione BFS: il padre di v è fra i nodi precedenti, e i padri non decrescono
        let mut parents: Vec<usize> = (1..n).map(|v| rng.below(v)).collect();
        parents.sort();
        let mut t = vec![Vec::new(); n];
        for (k, &p) in parents.iter().enumerate() {
            t[p].push(k + 1);
        }
        t
    }

    fn bits(s: &str) -> Vec<bool> {
        s.chars().map(|c| c == '1').collect()
    }

    #[test]
    fn e69_louds() {
        // l'albero della lavagna: 001 001 01 01 1 1 1
        let t = vec![vec![1, 2], vec![3, 4], vec![5], vec![6], vec![], vec![], vec![]];
        assert_eq!(e69_louds_encode(&t), bits("0010010101111"));
        assert_eq!(e69_louds_decode(&bits("0010010101111")), t);
        let mut rng = Rng(69);
        for n in 1..60 {
            let t = rand_tree(&mut rng, n);
            let b = e69_louds_encode(&t);
            assert_eq!(b.len(), 2 * n - 1);
            assert_eq!(e69_louds_decode(&b), t);
        }
    }

    #[test]
    fn e70_cartesian_tree() {
        let a = [2, 1, 1, 3, 2, 2, 1, 2]; // esempio della lavagna
        let (root, l, r) = e70_cartesian(&a);
        assert_eq!(root, Some(1));
        assert_eq!((l[6], r[6]), (Some(4), Some(7)));
        let mut rng = Rng(70);
        for _ in 0..300 {
            let n = 1 + rng.below(30);
            let a: Vec<i64> = (0..n).map(|_| rng.below(5) as i64).collect();
            let (root, l, r) = e70_cartesian(&a);
            // proprietà: ogni nodo è il minimo più a sinistra del suo sottoalbero (= un intervallo)
            fn check(v: Option<usize>, lo: usize, hi: usize, a: &[i64], l: &[Option<usize>], r: &[Option<usize>]) {
                if lo >= hi {
                    assert_eq!(v, None);
                    return;
                }
                let m = (lo..hi).fold(lo, |b, x| if a[x] < a[b] { x } else { b });
                assert_eq!(v, Some(m), "a={a:?} [{lo},{hi})");
                check(l[m], lo, m, a, l, r);
                check(r[m], m + 1, hi, a, l, r);
            }
            check(root, 0, n, &a, &l, &r);
        }
    }

    #[test]
    fn e71_block_rmq() {
        let mut rng = Rng(71);
        for n in 1..60 {
            let a: Vec<i64> = (0..n).map(|_| rng.below(6) as i64).collect();
            for b in 1..=5 {
                let q = E71BlockRmq::new(&a, b);
                for i in 0..n {
                    for j in i..n {
                        assert_eq!(q.rmq(i, j), brute(&a, i, j), "a={a:?} b={b} i={i} j={j}");
                    }
                }
            }
        }
        // tante forme? no: al più C_4 = 14 con b = 4
        let a: Vec<i64> = (0..20000).map(|_| rng.below(1 << 30) as i64).collect();
        assert!(E71BlockRmq::new(&a, 4).shapes() <= 14);
    }

    #[test]
    fn e72_colored() {
        let a = [2, 1, 1, 2, 2, 2, 1, 3]; // esempio della lezione / delle note
        assert_eq!(e72_distinct_segtree(&a, &[(3, 6)]), vec![vec![1, 2]]);
        let mut rng = Rng(72);
        for _ in 0..200 {
            let n = 1 + rng.below(40);
            let a: Vec<i64> = (0..n).map(|_| rng.below(6) as i64).collect();
            let qs: Vec<(usize, usize)> = (0..20).map(|_| { let i = rng.below(n); (i, i + rng.below(n - i)) }).collect();
            let want: Vec<Vec<i64>> = qs.iter().map(|&(i, j)| a[i..=j].iter().copied().collect::<BTreeSet<_>>().into_iter().collect()).collect();
            assert_eq!(e72_distinct_segtree(&a, &qs), want);
        }
    }
}
