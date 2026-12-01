//! Soluzioni di practice L17 (scritte da Claude, non dal prof). Fuori dal crate: non viene compilato.
//! Per provarle: copia le funzioni al posto delle tracce in src/lib.rs.

use std::collections::{BTreeSet, HashMap, VecDeque};

pub fn e69_louds_encode(children: &[Vec<usize>]) -> Vec<bool> {
    let mut out = Vec::with_capacity(2 * children.len());
    let mut q = VecDeque::from([0usize]);
    while let Some(v) = q.pop_front() {
        for &c in &children[v] {
            out.push(false);
            q.push_back(c);
        }
        out.push(true);
    }
    out
}

pub fn e69_louds_decode(bits: &[bool]) -> Vec<Vec<usize>> {
    let mut degrees = Vec::new();
    let mut d = 0;
    for &b in bits {
        if b {
            degrees.push(d);
            d = 0;
        } else {
            d += 1;
        }
    }
    let mut t = vec![Vec::new(); degrees.len()];
    let mut next = 1;
    for (v, &d) in degrees.iter().enumerate() {
        for _ in 0..d {
            t[v].push(next);
            next += 1;
        }
    }
    t
}

pub fn e70_cartesian(a: &[i64]) -> (Option<usize>, Vec<Option<usize>>, Vec<Option<usize>>) {
    let n = a.len();
    let (mut l, mut r) = (vec![None; n], vec![None; n]);
    let mut st: Vec<usize> = Vec::new();
    for x in 0..n {
        let mut last = None;
        // solo gli elementi STRETTAMENTE maggiori: a parità resta in alto il più a sinistra
        while let Some(&t) = st.last() {
            if a[t] > a[x] { last = st.pop(); } else { break; }
        }
        l[x] = last;
        if let Some(&t) = st.last() {
            r[t] = Some(x);
        }
        st.push(x);
    }
    (st.first().copied(), l, r)
}

pub struct E71BlockRmq {
    a: Vec<i64>,
    b: usize,
    code: Vec<u64>,
    tables: HashMap<u64, Vec<u8>>,
}

fn shape(v: &[i64]) -> u64 {
    let (root, l, r) = e70_cartesian(v);
    fn enc(u: Option<usize>, l: &[Option<usize>], r: &[Option<usize>], c: &mut u64) {
        if let Some(u) = u {
            *c = (*c << 1) | 1;
            enc(l[u], l, r, c);
            *c <<= 1;
            enc(r[u], l, r, c);
        }
    }
    let mut c = 1;
    enc(root, &l, &r, &mut c);
    c
}

impl E71BlockRmq {
    pub fn new(a: &[i64], b: usize) -> Self {
        let n = a.len();
        let mut code = Vec::new();
        let mut tables = HashMap::new();
        for t in 0..n.div_ceil(b) {
            let blk: Vec<i64> = (0..b).map(|x| a.get(t * b + x).copied().unwrap_or(i64::MAX)).collect();
            let c = shape(&blk);
            code.push(c);
            tables.entry(c).or_insert_with(|| {
                let mut tab = vec![0u8; b * b];
                for i in 0..b {
                    let mut m = i;
                    for j in i..b {
                        if blk[j] < blk[m] { m = j; }
                        tab[i * b + j] = m as u8;
                    }
                }
                tab
            });
        }
        E71BlockRmq { a: a.to_vec(), b, code, tables }
    }

    fn inb(&self, t: usize, i: usize, j: usize) -> usize {
        t * self.b + self.tables[&self.code[t]][i * self.b + j] as usize
    }

    pub fn rmq(&self, i: usize, j: usize) -> usize {
        let b = self.b;
        let (ti, tj) = (i / b, j / b);
        if ti == tj {
            return self.inb(ti, i % b, j % b);
        }
        let better = |x: usize, y: usize| if self.a[x] <= self.a[y] { x } else { y };
        let mut best = self.inb(ti, i % b, b - 1);
        for t in ti + 1..tj {
            best = better(best, self.inb(t, 0, b - 1)); // qui basta una scansione dei blocchi
        }
        better(best, self.inb(tj, 0, j % b))
    }

    pub fn shapes(&self) -> usize {
        self.tables.len()
    }
}

pub fn e72_distinct_segtree(a: &[i64], queries: &[(usize, usize)]) -> Vec<Vec<i64>> {
    let n = a.len();
    let mut sz = 1;
    while sz < n { sz *= 2; }
    let mut t: Vec<BTreeSet<i64>> = vec![BTreeSet::new(); 2 * sz];
    for i in 0..n {
        t[sz + i].insert(a[i]);
    }
    for v in (1..sz).rev() {
        let mut s = t[2 * v].clone();
        s.extend(t[2 * v + 1].iter().copied());
        t[v] = s;
    }
    queries
        .iter()
        .map(|&(i, j)| {
            let mut out = BTreeSet::new();
            let (mut l, mut r) = (i + sz, j + sz + 1);
            while l < r {
                if l & 1 == 1 { out.extend(t[l].iter().copied()); l += 1; }
                if r & 1 == 1 { r -= 1; out.extend(t[r].iter().copied()); }
                l /= 2;
                r /= 2;
            }
            out.into_iter().collect()
        })
        .collect()
}
