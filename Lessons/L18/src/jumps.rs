//! [claude] Salti tra inversioni (Codeforces 2031D, "Penchick and Desert Rabbit"), impostato a L18.
//! Da i si può saltare a j < i con a[j] > a[i] o a j > i con a[j] < a[i]: i salti sono le INVERSIONI,
//! e si possono rifare all'indietro. Per ogni i: il valore massimo raggiungibile.
//!
//! - `brute`: BFS sul grafo delle inversioni, Θ(n^2) per sorgente → Θ(n^3) in tutto (solo per i test).
//! - `brute_components`: componenti connesse con union-find su tutte le inversioni, Θ(n^2 α).
//! - `lecture_idea_one_step`: l'idea rimasta a metà a fine lezione ("prendi l'elemento più a destra
//!   più piccolo di te, poi il massimo del prefisso fino a lì"), applicata UNA volta. Non basta: vedi i test.
//! - la soluzione completa è `prof_blog::group_max` (tagli: max(a[0..=i]) <= min(a[i+1..])).

use std::collections::VecDeque;

pub fn brute(a: &[u64]) -> Vec<u64> {
    let n = a.len();
    (0..n)
        .map(|s| {
            let mut seen = vec![false; n];
            let mut q = VecDeque::from([s]);
            seen[s] = true;
            let mut best = a[s];
            while let Some(x) = q.pop_front() {
                best = best.max(a[x]);
                for y in 0..n {
                    let edge = (y < x && a[y] > a[x]) || (y > x && a[y] < a[x]);
                    if edge && !seen[y] {
                        seen[y] = true;
                        q.push_back(y);
                    }
                }
            }
            best
        })
        .collect()
}

pub fn brute_components(a: &[u64]) -> Vec<u64> {
    let n = a.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut Vec<usize>, x: usize) -> usize {
        let mut r = x;
        while p[r] != r {
            r = p[r];
        }
        let mut y = x;
        while p[y] != r {
            let nx = p[y];
            p[y] = r;
            y = nx;
        }
        r
    }
    for x in 0..n {
        for y in x + 1..n {
            if a[x] > a[y] {
                let (rx, ry) = (find(&mut parent, x), find(&mut parent, y));
                parent[rx] = ry;
            }
        }
    }
    let mut best = vec![0u64; n];
    for x in 0..n {
        let r = find(&mut parent, x);
        best[r] = best[r].max(a[x]);
    }
    (0..n).map(|x| { let r = find(&mut parent, x); best[r] }).collect()
}

/// L'idea a fine lezione, presa alla lettera: risposta(i) = max del prefisso fino all'elemento più a
/// destra che è più piccolo di a[i] (se c'è), altrimenti max del prefisso fino a i.
pub fn lecture_idea_one_step(a: &[u64]) -> Vec<u64> {
    let n = a.len();
    let mut pmax = a.to_vec();
    for i in 1..n {
        pmax[i] = pmax[i].max(pmax[i - 1]);
    }
    (0..n)
        .map(|i| match (i + 1..n).rev().find(|&j| a[j] < a[i]) {
            Some(r) => pmax[r],
            None => pmax[i],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prof_blog::group_max;

    const J: [u64; 9] = [3, 5, 1, 8, 2, 10, 9, 12, 11];

    #[test]
    fn board_example() {
        let want = vec![8, 8, 8, 8, 8, 10, 10, 12, 12];
        assert_eq!(brute(&J), want);
        assert_eq!(brute_components(&J), want);
        assert_eq!(group_max(&J), want);
        // l'idea "a un passo" sbaglia già sulla lavagna: per l'1 (posizione 2) non c'è niente di più
        // piccolo a destra e il prefisso dà 5, ma 1 → 5 → 2 → 8.
        assert_eq!(lecture_idea_one_step(&J), vec![8, 8, 5, 8, 8, 10, 10, 12, 12]);
    }

    #[test]
    fn one_step_is_not_enough() {
        // Altri due casi. 3 → 1 → 6 → 4 → 9: per 3 il più piccolo a destra è 1 (pos 2),
        // il max del prefisso fino a lì è 6, ma da 6 si salta a 4 e da 4 a 9.
        let a = [3, 6, 1, 9, 4];
        assert_eq!(brute(&a), vec![9, 9, 9, 9, 9]);
        assert_eq!(lecture_idea_one_step(&a)[0], 6);
        // e se non c'è niente di più piccolo a destra non basta il prefisso: 3 → 5 → 4 → 9
        let b = [5, 3, 9, 4];
        assert_eq!(brute(&b), vec![9, 9, 9, 9]);
        assert_eq!(lecture_idea_one_step(&b)[1], 5);
        assert_eq!(group_max(&a), brute(&a));
        assert_eq!(group_max(&b), brute(&b));
    }

    #[test]
    fn brute_versions_agree() {
        let mut s = 5u64;
        for n in 1..30 {
            for _ in 0..10 {
                let a: Vec<u64> = (0..n).map(|_| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s % 8 }).collect();
                assert_eq!(brute(&a), brute_components(&a), "a={a:?}");
            }
        }
    }
}
