//! [claude] Solution #4 completa: O(1) per query, Θ(n) parole (L17, 23/11/2026).
//! Il prof a lezione ha dato solo l'intuizione; questa implementazione è mia e segue le sue
//! note 2026 (blocchi piccoli, forma dell'albero cartesiano del blocco -> tabella di risposte),
//! con la codifica a 2 bit per nodo per alberi binari:
//! "(" , sottoalbero sinistro, ")" , sottoalbero destro.
//!
//! - Blocchi di b elementi (l'ultimo completato con +∞).
//! - Per ogni blocco: il codice della forma del suo albero cartesiano (2b bit, sta in un u64).
//! - Per ogni forma che compare: tabella b×b con le risposte (posizione nel blocco).
//! - Sparse table sui minimi dei blocchi (come Solution #3).
//! Query: al più tre lookup in tabella / sparse table.

use std::collections::HashMap;

pub struct BlockRmq<'a> {
    a: &'a [i64],
    b: usize,
    tab_id: Vec<u32>,                // per ogni blocco: indice della tabella della sua forma
    tables: Vec<Vec<u8>>,            // una tabella per forma: (i*b + j) -> posizione nel blocco
    st: Vec<Vec<usize>>,             // sparse table sui blocchi: st[k][t] = blocco col minimo
    block_min: Vec<usize>,           // posizione (in a) del minimo di ogni blocco
}

/// Forma dell'albero cartesiano di `v`, codificata in 2·len bit (minimo più a sinistra = radice).
pub fn shape_code(v: &[i64]) -> u64 {
    // costruzione con lo stack (Θ(len))
    let n = v.len();
    let (mut l, mut r) = (vec![usize::MAX; n], vec![usize::MAX; n]);
    let mut st: Vec<usize> = Vec::new();
    for x in 0..n {
        let mut last = usize::MAX;
        while let Some(&t) = st.last() {
            if v[t] > v[x] { last = st.pop().unwrap(); } else { break; }
        }
        l[x] = last;
        if let Some(&t) = st.last() { r[t] = x; }
        st.push(x);
    }
    fn enc(u: usize, l: &[usize], r: &[usize], c: &mut u64) {
        if u == usize::MAX { return; }
        *c = (*c << 1) | 1; // "("
        enc(l[u], l, r, c);
        *c <<= 1; // ")"
        enc(r[u], l, r, c);
    }
    let mut c = 1u64; // un 1 iniziale per distinguere gli zeri in testa
    if n > 0 { enc(st[0], &l, &r, &mut c); }
    c
}

impl<'a> BlockRmq<'a> {
    pub fn new(a: &'a [i64]) -> Self {
        let n = a.len().max(1);
        // b = max(1, floor(log2 n / 4)): come nella lezione (1/4 log n). Codice di 2b bit.
        let lg = (usize::BITS - 1 - n.leading_zeros()) as usize;
        Self::with_block(a, (lg / 4).max(1))
    }

    pub fn with_block(a: &'a [i64], b: usize) -> Self {
        assert!(b >= 1 && 2 * b < 63);
        let n = a.len();
        let nb = n.div_ceil(b);
        let mut tab_id = Vec::with_capacity(nb);
        let mut id_of: HashMap<u64, u32> = HashMap::new(); // forma -> indice (solo in costruzione)
        let mut tables: Vec<Vec<u8>> = Vec::new();
        let mut block_min = Vec::with_capacity(nb);
        let mut buf = vec![0i64; b];
        for t in 0..nb {
            for x in 0..b {
                buf[x] = if t * b + x < n { a[t * b + x] } else { i64::MAX };
            }
            let c = shape_code(&buf);
            // la tabella dipende solo dalla forma: la calcolo (a forza bruta) la prima volta
            let id = *id_of.entry(c).or_insert_with(|| {
                let mut tab = vec![0u8; b * b];
                for i in 0..b {
                    let mut m = i;
                    for j in i..b {
                        if buf[j] < buf[m] { m = j; }
                        tab[i * b + j] = m as u8;
                    }
                }
                tables.push(tab);
                (tables.len() - 1) as u32
            });
            tab_id.push(id);
            let tab = &tables[id as usize];
            block_min.push(t * b + tab[b - 1] as usize);
        }
        // sparse table sui minimi dei blocchi
        let mut st = vec![(0..nb).collect::<Vec<usize>>()];
        let mut k = 1;
        while (1usize << k) <= nb {
            let half = 1 << (k - 1);
            let prev = &st[k - 1];
            let row: Vec<usize> = (0..=nb - (1 << k))
                .map(|t| {
                    let (x, y) = (prev[t], prev[t + half]);
                    if a[block_min[x]] <= a[block_min[y]] { x } else { y }
                })
                .collect();
            st.push(row);
            k += 1;
        }
        BlockRmq { a, b, tab_id, tables, st, block_min }
    }

    fn in_block(&self, t: usize, i: usize, j: usize) -> usize {
        t * self.b + self.tables[self.tab_id[t] as usize][i * self.b + j] as usize
    }

    fn better(&self, x: usize, y: usize) -> usize {
        if self.a[x] <= self.a[y] { x } else { y }
    }

    /// Posizione del minimo (il più a sinistra) di a[i..=j], i <= j.
    pub fn rmq(&self, i: usize, j: usize) -> usize {
        let (ti, tj) = (i / self.b, j / self.b);
        if ti == tj {
            return self.in_block(ti, i % self.b, j % self.b);
        }
        let mut best = self.in_block(ti, i % self.b, self.b - 1);
        if ti + 1 < tj {
            let (l, r) = (ti + 1, tj - 1);
            let k = (usize::BITS - 1 - (r - l + 1).leading_zeros()) as usize;
            let (x, y) = (self.st[k][l], self.st[k][r + 1 - (1 << k)]);
            let m = self.better(self.block_min[x], self.block_min[y]);
            best = self.better(best, m);
        }
        self.better(best, self.in_block(tj, 0, j % self.b))
    }

    pub fn distinct_shapes(&self) -> usize {
        self.tables.len()
    }
}

/// Numero di Catalan C_m = numero di alberi binari con m nodi.
pub fn catalan(m: u64) -> u64 {
    (0..m).fold(1u64, |c, i| c * 2 * (2 * i + 1) / (i + 2))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn brute(a: &[i64], i: usize, j: usize) -> usize {
        (i..=j).fold(i, |b, x| if a[x] < a[b] { x } else { b })
    }

    fn rnd(s: &mut u64, m: u64) -> i64 {
        *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17;
        (*s % m) as i64
    }

    #[test]
    fn same_shape_same_answers() {
        assert_eq!(shape_code(&[3, 1, 2]), shape_code(&[9, 4, 7]));
        assert_ne!(shape_code(&[2, 1]), shape_code(&[1, 2]));
    }

    #[test]
    fn shapes_are_catalan() {
        // tutte le permutazioni di 0..5 producono esattamente C_5 = 42 forme distinte
        let mut seen = HashSet::new();
        let mut p = [0i64, 1, 2, 3, 4];
        fn perms(k: usize, p: &mut [i64; 5], seen: &mut HashSet<u64>) {
            if k == 5 { seen.insert(shape_code(p)); return; }
            for i in k..5 { p.swap(k, i); perms(k + 1, p, seen); p.swap(k, i); }
        }
        perms(0, &mut p, &mut seen);
        assert_eq!(seen.len() as u64, catalan(5));
        assert_eq!(catalan(5), 42);
        assert!(catalan(8) <= 1 << 16); // C_b <= 4^b
    }

    #[test]
    fn all_ranges_vs_brute_many_block_sizes() {
        let mut s = 31337u64;
        for n in 1..70 {
            let a: Vec<i64> = (0..n).map(|_| rnd(&mut s, 6)).collect();
            for b in 1..=6 {
                let q = BlockRmq::with_block(&a, b);
                for i in 0..n {
                    for j in i..n {
                        assert_eq!(q.rmq(i, j), brute(&a, i, j), "a={a:?} b={b} i={i} j={j}");
                    }
                }
            }
        }
    }

    #[test]
    fn few_shapes_on_a_big_array() {
        let mut s = 5u64;
        let a: Vec<i64> = (0..1 << 16).map(|_| rnd(&mut s, 1_000_000)).collect();
        let q = BlockRmq::new(&a); // n = 2^16, b = 4: al più C_4 = 14 forme
        assert!(q.distinct_shapes() as u64 <= catalan(4));
        for _ in 0..2000 {
            let i = rnd(&mut s, a.len() as u64) as usize;
            let j = i + rnd(&mut s, (a.len() - i) as u64) as usize;
            assert_eq!(q.rmq(i, j), brute(&a, i, j));
        }
    }
}
