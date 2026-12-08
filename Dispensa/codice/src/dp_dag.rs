//! Cap. 22: DP (2) — i DAG come metodo e la LCS (L20).
use std::collections::VecDeque;

// inizio:robber
/// Facebook Robber: mai due case adiacenti. Sul DAG (sorgente finta, peso = valore della casa d'arrivo)
/// bastano gli archi i -> i+2 e i -> i+3: un arco più lungo i -> k è battuto da i -> i+2 -> k (valori >= 0).
/// Con 2 archi per nodo il cammino più lungo è Theta(n); come ricorrenza: R(i) = max(R(i-1), R(i-2) + r_i).
pub fn robber(r: &[u64]) -> u64 {
    let (mut r2, mut r1) = (0u64, 0u64); // R(i-2), R(i-1)
    for &x in r {
        (r2, r1) = (r1, r1.max(r2 + x)); // lascio la casa i, oppure la prendo e salto la i-1
    }
    r1
}
// fine:robber

// inizio:snakes
/// Snakes and Ladders: minimo numero di lanci da 1 a n. `to[s]` = dove si finisce arrivando in s
/// (s stesso, o la fine di una scala/serpente). I serpenti creano cicli: non è un DAG, ma ogni lancio
/// costa 1, quindi basta una BFS. Theta(6n).
pub fn snakes_ladders(n: usize, salti: &[(usize, usize)]) -> Option<usize> {
    let mut to: Vec<usize> = (0..=n).collect();
    for &(s, t) in salti {
        to[s] = t;
    }
    let mut dist = vec![usize::MAX; n + 1];
    dist[to[1]] = 0;
    let mut coda = VecDeque::from([to[1]]);
    while let Some(u) = coda.pop_front() {
        for d in 1..=6 {
            if u + d > n {
                break;
            }
            let v = to[u + d];
            if dist[v] == usize::MAX {
                dist[v] = dist[u] + 1;
                coda.push_back(v);
            }
        }
    }
    (dist[n] != usize::MAX).then_some(dist[n])
}
// fine:snakes

// inizio:mincost
/// Minimum Cost Path (solo giù o destra): M(i,j) = A[i][j] + min(M(i-1,j), M(i,j-1)). Theta(nm).
pub fn min_cost_path(a: &[Vec<i64>]) -> i64 {
    let (n, m) = (a.len(), a[0].len());
    let mut t = vec![vec![0i64; m]; n];
    for i in 0..n {
        for j in 0..m {
            let prima = match (i, j) {
                (0, 0) => 0,
                (0, _) => t[0][j - 1],          // prima riga: si arriva solo da sinistra
                (_, 0) => t[i - 1][0],          // prima colonna: solo dall'alto
                _ => t[i - 1][j].min(t[i][j - 1]),
            };
            t[i][j] = a[i][j] + prima;
        }
    }
    t[n - 1][m - 1]
}
// fine:mincost

// inizio:lcs
/// LCS: t[i][j] = lunghezza della LCS dei prefissi s1[..i] e s2[..j]. Theta(nm) tempo e spazio.
/// Restituisce la lunghezza e una LCS (ricostruita all'indietro seguendo le "frecce").
pub fn lcs(s1: &[u8], s2: &[u8]) -> (usize, Vec<u8>) {
    let (n, m) = (s1.len(), s2.len());
    let mut t = vec![vec![0usize; m + 1]; n + 1]; // riga 0 e colonna 0: un prefisso vuoto -> 0
    for i in 1..=n {
        for j in 1..=m {
            t[i][j] = if s1[i - 1] == s2[j - 1] {
                1 + t[i - 1][j - 1] // match: la diagonale (mai sinistra + 1: riuserebbe lo stesso simbolo)
            } else {
                t[i][j - 1].max(t[i - 1][j])
            };
        }
    }
    let (mut i, mut j, mut ris) = (n, m, Vec::new());
    while i > 0 && j > 0 {
        if s1[i - 1] == s2[j - 1] {
            ris.push(s1[i - 1]);
            i -= 1;
            j -= 1;
        } else if t[i - 1][j] >= t[i][j - 1] {
            i -= 1;
        } else {
            j -= 1;
        }
    }
    ris.reverse();
    (t[n][m], ris)
}
// fine:lcs

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn esempi_delle_slide() {
        assert_eq!(robber(&[2, 7, 9, 3, 1, 5, 8]), 20);
        let tab = [(3, 22), (5, 8), (11, 26), (20, 29), (27, 1), (21, 9), (17, 4), (19, 7)];
        assert_eq!(snakes_ladders(30, &tab), Some(3));
        assert_eq!(min_cost_path(&[vec![1, 2, 6, 9], vec![0, 0, 3, 1], vec![1, 7, 7, 2]]), 7);
        assert_eq!(lcs(b"ABCBDAB", b"BDCABA"), (4, b"BCBA".to_vec()));
    }

    #[test]
    fn casuali() {
        let mut r = Rng(2222);
        for n in 0..14usize {
            let v: Vec<u64> = (0..n).map(|_| r.below(15)).collect();
            let brute = (0u32..1 << n).filter(|&s| s & (s >> 1) == 0).map(|s| (0..n).filter(|&i| s >> i & 1 == 1).map(|i| v[i]).sum()).max().unwrap();
            assert_eq!(robber(&v), brute);
            let a: Vec<u8> = (0..n).map(|_| b"AB"[r.below(2) as usize]).collect();
            let b: Vec<u8> = (0..n / 2 + 1).map(|_| b"AB"[r.below(2) as usize]).collect();
            let (l, s) = lcs(&a, &b);
            let sotto = |x: &[u8], y: &[u8]| { let mut it = y.iter(); x.iter().all(|c| it.any(|z| z == c)) };
            assert!(sotto(&s, &a) && sotto(&s, &b) && s.len() == l);
            let best = (0u32..1 << n).map(|m| (0..n).filter(|&i| m >> i & 1 == 1).map(|i| a[i]).collect::<Vec<u8>>()).filter(|x| sotto(x, &b)).map(|x| x.len()).max().unwrap();
            assert_eq!(l, best);
        }
    }
}
