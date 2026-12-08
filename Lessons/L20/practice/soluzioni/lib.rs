//! Soluzioni (Claude) degli esercizi L20. NON è compilato: copialo al posto di src/lib.rs solo per controllare.
use std::collections::VecDeque;

pub fn e83_snakes_ladders(n: usize, jump: &[(usize, usize)]) -> Option<usize> {
    let mut to: Vec<usize> = (0..=n).collect();
    for &(s, t) in jump {
        to[s] = t;
    }
    let mut dist = vec![usize::MAX; n + 1];
    let start = to[1];
    dist[start] = 0;
    let mut q = VecDeque::from([start]);
    while let Some(u) = q.pop_front() {
        if u == n {
            return Some(dist[u]);
        }
        for d in 1..=6 {
            if u + d > n {
                break;
            }
            let v = to[u + d];
            if dist[v] == usize::MAX {
                dist[v] = dist[u] + 1;
                q.push_back(v);
            }
        }
    }
    None
}

pub fn e84_min_cost_path(a: &[Vec<i64>]) -> (i64, Vec<(usize, usize)>) {
    let (n, m) = (a.len(), a[0].len());
    let mut t = vec![vec![0i64; m]; n];
    for i in 0..n {
        for j in 0..m {
            t[i][j] = a[i][j]
                + match (i, j) {
                    (0, 0) => 0,
                    (0, _) => t[0][j - 1],
                    (_, 0) => t[i - 1][0],
                    _ => t[i - 1][j].min(t[i][j - 1]),
                };
        }
    }
    let (mut i, mut j) = (n - 1, m - 1);
    let mut p = vec![(i, j)];
    while (i, j) != (0, 0) {
        if i == 0 || (j > 0 && t[i][j - 1] <= t[i - 1][j]) { j -= 1 } else { i -= 1 }
        p.push((i, j));
    }
    p.reverse();
    (t[n - 1][m - 1], p)
}

pub fn e85_lcs(s1: &[u8], s2: &[u8]) -> (usize, Vec<u8>) {
    let (n, m) = (s1.len(), s2.len());
    let mut t = vec![vec![0usize; m + 1]; n + 1];
    for i in 1..=n {
        for j in 1..=m {
            t[i][j] = if s1[i - 1] == s2[j - 1] { 1 + t[i - 1][j - 1] } else { t[i][j - 1].max(t[i - 1][j]) };
        }
    }
    let (mut i, mut j, mut out) = (n, m, Vec::new());
    while i > 0 && j > 0 {
        if s1[i - 1] == s2[j - 1] {
            out.push(s1[i - 1]);
            i -= 1;
            j -= 1;
        } else if t[i - 1][j] >= t[i][j - 1] {
            i -= 1;
        } else {
            j -= 1;
        }
    }
    out.reverse();
    (t[n][m], out)
}

pub fn e86_lcs_len_small_space(s1: &[u8], s2: &[u8]) -> usize {
    let (long, short) = if s1.len() >= s2.len() { (s1, s2) } else { (s2, s1) };
    let m = short.len();
    let (mut prev, mut cur) = (vec![0usize; m + 1], vec![0usize; m + 1]);
    for &c in long {
        for j in 1..=m {
            cur[j] = if c == short[j - 1] { 1 + prev[j - 1] } else { cur[j - 1].max(prev[j]) };
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[m]
}
