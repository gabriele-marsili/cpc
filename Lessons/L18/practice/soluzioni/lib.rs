//! Soluzioni (Claude) degli esercizi L18. NON è compilato: copialo al posto di src/lib.rs solo per controllare.
use std::collections::HashMap;

pub fn e74_previous_occurrences(a: &[i64]) -> Vec<i64> {
    let mut last = HashMap::new();
    a.iter().enumerate().map(|(p, &c)| last.insert(c, p as i64).unwrap_or(-1)).collect()
}

pub struct E75Distinct {
    a: Vec<i64>,
    p: Vec<i64>,
    t: Vec<Vec<usize>>, // t[k][i] = posizione del minimo di p[i..i + 2^k]
}

impl E75Distinct {
    pub fn new(a: &[i64]) -> Self {
        let p = e74_previous_occurrences(a);
        let n = p.len();
        let mut t = vec![(0..n).collect::<Vec<usize>>()];
        let mut k = 1;
        while (1 << k) <= n {
            let prev = &t[k - 1];
            let row: Vec<usize> = (0..=n - (1 << k))
                .map(|i| {
                    let (x, y) = (prev[i], prev[i + (1 << (k - 1))]);
                    if p[y] < p[x] { y } else { x }
                })
                .collect();
            t.push(row);
            k += 1;
        }
        E75Distinct { a: a.to_vec(), p, t }
    }

    fn rmq(&self, i: usize, j: usize) -> usize {
        let k = (usize::BITS - 1 - (j - i + 1).leading_zeros()) as usize;
        let (x, y) = (self.t[k][i], self.t[k][j + 1 - (1 << k)]);
        if self.p[y] < self.p[x] { y } else { x }
    }

    fn go(&self, i: i64, l: i64, r: i64, out: &mut Vec<i64>, calls: &mut usize) {
        *calls += 1;
        if l > r {
            return;
        }
        let m = self.rmq(l as usize, r as usize);
        if self.p[m] >= i {
            return;
        }
        out.push(self.a[m]);
        self.go(i, l, m as i64 - 1, out, calls);
        self.go(i, m as i64 + 1, r, out, calls);
    }

    pub fn query(&self, i: usize, j: usize) -> (Vec<i64>, usize) {
        let (mut out, mut calls) = (Vec::new(), 0);
        self.go(i as i64, i as i64, j as i64, &mut out, &mut calls);
        (out, calls)
    }
}

pub fn e76_jumps(a: &[u64]) -> Vec<u64> {
    let n = a.len();
    let mut pmax = a.to_vec();
    for i in 1..n {
        pmax[i] = pmax[i].max(pmax[i - 1]);
    }
    let mut ans = vec![0; n];
    let mut smin = u64::MAX; // min di a[i+1..]; MAX = suffisso vuoto: dopo l'ultima posizione c'è sempre un taglio
    for i in (0..n).rev() {
        ans[i] = if pmax[i] > smin { ans[i + 1] } else { pmax[i] };
        smin = smin.min(a[i]);
    }
    ans
}

pub fn e77_count_distinct_offline(a: &[i64], queries: &[(usize, usize)]) -> Vec<usize> {
    let n = a.len();
    let prev = e74_previous_occurrences(a);
    let mut ft = vec![0i64; n + 1];
    fn add(ft: &mut [i64], mut i: usize, v: i64) {
        i += 1;
        while i < ft.len() {
            ft[i] += v;
            i += i & i.wrapping_neg();
        }
    }
    fn sum(ft: &[i64], mut i: usize) -> i64 {
        // somma di [0, i)
        let mut s = 0;
        while i > 0 {
            s += ft[i];
            i -= i & i.wrapping_neg();
        }
        s
    }
    let mut order: Vec<usize> = (0..queries.len()).collect();
    order.sort_by_key(|&q| queries[q].1);
    let mut ans = vec![0; queries.len()];
    let mut p = 0;
    for q in order {
        let (i, j) = queries[q];
        while p <= j {
            add(&mut ft, p, 1);
            if prev[p] >= 0 {
                add(&mut ft, prev[p] as usize, -1);
            }
            p += 1;
        }
        ans[q] = (sum(&ft, j + 1) - sum(&ft, i)) as usize;
    }
    ans
}
