//! L20 (02/12/2026) — DP con i DAG: Facebook Robber, Snakes and Ladders, Minimum Cost Path, LCS.
//!
//! Esercizi: sostituisci ogni todo!() con la tua implementazione.
//! Test: cargo test -p practice_l20   (un esercizio: cargo test -p practice_l20 e85)

#![allow(unused_variables)] // le tracce con todo!() non usano i parametri

#[cfg(test)]
mod util;

/// E83 — Snakes and Ladders (l'esercizio lasciato dal prof): caselle 1..=n, dado 1..6, `jump` = coppie
/// (da, a) per scale e serpenti. Numero minimo di lanci da 1 a n (scegli tu il numero del dado), None se
/// impossibile. Oltre n non si va. Attenzione: i serpenti creano cicli, quindi NON è un DAG.
/// Obiettivo: Θ(n). Rust: `VecDeque`, `Option<usize>`.
pub fn e83_snakes_ladders(n: usize, jump: &[(usize, usize)]) -> Option<usize> {
    todo!()
}

/// E84 — Minimum Cost Path: costo minimo da (0,0) a (n-1,m-1) muovendosi solo giù o a destra, e le celle
/// del cammino in ordine. Obiettivo: Θ(nm). Rust: `Vec<Vec<i64>>`, match su tuple `(i, j)`.
pub fn e84_min_cost_path(a: &[Vec<i64>]) -> (i64, Vec<(usize, usize)>) {
    todo!()
}

/// E85 — LCS: lunghezza e UNA sottosequenza comune più lunga, ricostruita all'indietro dalla tabella.
/// Obiettivo: Θ(nm) tempo e spazio. Rust: `&[u8]` (b"ABCBDAB"), `Vec::reverse`.
pub fn e85_lcs(s1: &[u8], s2: &[u8]) -> (usize, Vec<u8>) {
    todo!()
}

/// E86 — Solo la lunghezza della LCS in O(min(n, m)) spazio (due righe, la stringa più corta sulle colonne).
/// Rust: `std::mem::swap` tra due `Vec`.
pub fn e86_lcs_len_small_space(s1: &[u8], s2: &[u8]) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Rng;

    const BOARD: [(usize, usize); 8] = [(3, 22), (5, 8), (11, 26), (20, 29), (27, 1), (21, 9), (17, 4), (19, 7)];

    #[test]
    fn e83_board() {
        assert_eq!(e83_snakes_ladders(30, &BOARD), Some(3));
        assert_eq!(e83_snakes_ladders(30, &[]), Some(5));
        // un muro di serpenti: dalle caselle 2..=7 si torna sempre a 1
        let wall: Vec<(usize, usize)> = (2..=7).map(|s| (s, 1)).collect();
        assert_eq!(e83_snakes_ladders(10, &wall), None);
    }

    fn is_subseq(sub: &[u8], s: &[u8]) -> bool {
        let mut it = s.iter();
        sub.iter().all(|c| it.any(|x| x == c))
    }

    #[test]
    fn e84_slide() {
        let a = vec![vec![1, 2, 6, 9], vec![0, 0, 3, 1], vec![1, 7, 7, 2]];
        let (c, p) = e84_min_cost_path(&a);
        assert_eq!(c, 7);
        assert_eq!(p.first(), Some(&(0, 0)));
        assert_eq!(p.last(), Some(&(2, 3)));
        assert_eq!(p.iter().map(|&(i, j)| a[i][j]).sum::<i64>(), 7);
    }

    #[test]
    fn e84_random() {
        fn brute(a: &[Vec<i64>], i: usize, j: usize) -> i64 {
            let (n, m) = (a.len(), a[0].len());
            if (i, j) == (n - 1, m - 1) { return a[i][j]; }
            let mut b = i64::MAX;
            if i + 1 < n { b = b.min(brute(a, i + 1, j)); }
            if j + 1 < m { b = b.min(brute(a, i, j + 1)); }
            a[i][j] + b
        }
        let mut r = Rng(84);
        for n in 1..6 {
            for m in 1..6 {
                let a: Vec<Vec<i64>> = (0..n).map(|_| (0..m).map(|_| r.below(20) as i64 - 5).collect()).collect();
                let (c, p) = e84_min_cost_path(&a);
                assert_eq!(c, brute(&a, 0, 0));
                assert_eq!(p.len(), n + m - 1);
                for w in p.windows(2) {
                    let ((i1, j1), (i2, j2)) = (w[0], w[1]);
                    assert!((i2 == i1 + 1 && j2 == j1) || (i2 == i1 && j2 == j1 + 1), "mossa non valida");
                }
                assert_eq!(p.iter().map(|&(i, j)| a[i][j]).sum::<i64>(), c);
            }
        }
    }

    #[test]
    fn e85_e86_board_and_random() {
        let (l, s) = e85_lcs(b"ABCBDAB", b"BDCABA");
        assert_eq!(l, 4);
        assert_eq!(s.len(), 4);
        assert!(is_subseq(&s, b"ABCBDAB") && is_subseq(&s, b"BDCABA"));
        assert_eq!(e86_lcs_len_small_space(b"ABCBDAB", b"BDCABA"), 4);
        let mut r = Rng(85);
        for _ in 0..300 {
            let a: Vec<u8> = (0..r.below(9)).map(|_| b"ABC"[r.below(3)]).collect();
            let b: Vec<u8> = (0..r.below(9)).map(|_| b"ABC"[r.below(3)]).collect();
            let brute = (0u32..1 << a.len())
                .map(|mask| (0..a.len()).filter(|&i| mask >> i & 1 == 1).map(|i| a[i]).collect::<Vec<u8>>())
                .filter(|sub| is_subseq(sub, &b))
                .map(|sub| sub.len())
                .max()
                .unwrap();
            let (l, s) = e85_lcs(&a, &b);
            assert_eq!(l, brute);
            assert_eq!(s.len(), brute);
            assert!(is_subseq(&s, &a) && is_subseq(&s, &b));
            assert_eq!(e86_lcs_len_small_space(&a, &b), brute);
        }
    }
}
