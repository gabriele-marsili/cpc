//! Cap. 13-16: segment tree, strutture nei nodi, lazy propagation, persistenza (L13-L15).
use std::collections::HashMap;

// inizio:st
/// Segment tree per somme. Nodo radice = 1, figli di u = 2u e 2u+1; il nodo u copre [l, r].
/// Spazio 4n: basta sempre, anche quando n non è una potenza di 2.
pub struct SegTree {
    n: usize,
    t: Vec<i64>, // t[u] = somma di A[l..=r] (la "regola d'oro": la risposta per il suo intervallo)
}

impl SegTree {
    pub fn new(a: &[i64]) -> Self {
        let mut s = SegTree { n: a.len(), t: vec![0; 4 * a.len().max(1)] };
        if !a.is_empty() {
            s.build(1, 0, a.len() - 1, a);
        }
        s
    }
    fn build(&mut self, u: usize, l: usize, r: usize, a: &[i64]) {
        if l == r {
            self.t[u] = a[l]; // foglia
            return;
        }
        let m = (l + r) / 2;
        self.build(2 * u, l, m, a);
        self.build(2 * u + 1, m + 1, r, a);
        self.t[u] = self.t[2 * u] + self.t[2 * u + 1]; // combina i figli
    }

    /// A[i] += v: scendi verso la foglia i e ricalcola i nodi del cammino. Theta(log n)
    pub fn add(&mut self, i: usize, v: i64) {
        self.add_rec(1, 0, self.n - 1, i, v);
    }
    fn add_rec(&mut self, u: usize, l: usize, r: usize, i: usize, v: i64) {
        if l == r {
            self.t[u] += v;
            return;
        }
        let m = (l + r) / 2;
        if i <= m {
            self.add_rec(2 * u, l, m, i, v);
        } else {
            self.add_rec(2 * u + 1, m + 1, r, i, v);
        }
        self.t[u] = self.t[2 * u] + self.t[2 * u + 1];
    }

    /// Somma di A[i..=j]. Theta(log n): al più 4 nodi per livello.
    pub fn range_sum(&self, i: usize, j: usize) -> i64 {
        self.rs(1, 0, self.n - 1, i, j)
    }
    fn rs(&self, u: usize, l: usize, r: usize, i: usize, j: usize) -> i64 {
        if j < l || r < i {
            return 0; // nessuna sovrapposizione: l'elemento neutro
        }
        if i <= l && r <= j {
            return self.t[u]; // sovrapposizione totale: la risposta è nel nodo
        }
        let m = (l + r) / 2; // sovrapposizione parziale: entrambi i figli, poi combina
        self.rs(2 * u, l, m, i, j) + self.rs(2 * u + 1, m + 1, r, i, j)
    }
// fine:st

// inizio:search
    /// Valori NON negativi: la più piccola i con A[0] + ... + A[i] >= s (None se non esiste).
    /// Discesa dalla radice: Theta(log n).
    pub fn search(&self, mut s: i64) -> Option<usize> {
        if self.t[1] < s {
            return None; // senza questo controllo la discesa finirebbe nell'ultima foglia
        }
        let (mut u, mut l, mut r) = (1, 0, self.n - 1);
        while l < r {
            let m = (l + r) / 2;
            if self.t[2 * u] >= s {
                (u, r) = (2 * u, m); // basta la metà sinistra
            } else {
                s -= self.t[2 * u]; // la sinistra non basta: la prendo tutta e vado a destra
                (u, l) = (2 * u + 1, m + 1);
            }
        }
        Some(l)
    }
}
// fine:search

// inizio:gen
/// Segment tree GENERICO: funziona per qualsiasi operazione ASSOCIATIVA con elemento neutro.
pub struct SegGen<T: Copy> {
    n: usize,
    t: Vec<T>,
    comb: fn(T, T) -> T, // come si combinano le risposte di due intervalli adiacenti
    neutro: T,           // la risposta per l'intervallo vuoto (nessuna sovrapposizione)
}

impl<T: Copy> SegGen<T> {
    pub fn new(a: &[T], comb: fn(T, T) -> T, neutro: T) -> Self {
        let n = a.len();
        let mut s = SegGen { n, t: vec![neutro; 4 * n.max(1)], comb, neutro };
        s.build(1, 0, n - 1, a);
        s
    }
    fn build(&mut self, u: usize, l: usize, r: usize, a: &[T]) {
        if l == r {
            self.t[u] = a[l];
            return;
        }
        let m = (l + r) / 2;
        self.build(2 * u, l, m, a);
        self.build(2 * u + 1, m + 1, r, a);
        self.t[u] = (self.comb)(self.t[2 * u], self.t[2 * u + 1]);
    }
    /// A[i] = x
    pub fn set(&mut self, i: usize, x: T) {
        self.set_rec(1, 0, self.n - 1, i, x);
    }
    fn set_rec(&mut self, u: usize, l: usize, r: usize, i: usize, x: T) {
        if l == r {
            self.t[u] = x;
            return;
        }
        let m = (l + r) / 2;
        if i <= m { self.set_rec(2 * u, l, m, i, x) } else { self.set_rec(2 * u + 1, m + 1, r, i, x) }
        self.t[u] = (self.comb)(self.t[2 * u], self.t[2 * u + 1]);
    }
    pub fn query(&self, i: usize, j: usize) -> T {
        self.q(1, 0, self.n - 1, i, j)
    }
    fn q(&self, u: usize, l: usize, r: usize, i: usize, j: usize) -> T {
        if j < l || r < i {
            return self.neutro;
        }
        if i <= l && r <= j {
            return self.t[u];
        }
        let m = (l + r) / 2;
        (self.comb)(self.q(2 * u, l, m, i, j), self.q(2 * u + 1, m + 1, r, i, j)) // sinistra, poi destra
    }
}

/// Esempio: minimo con numero di occorrenze. Nodo = (minimo, quante volte compare).
pub fn comb_min_occ(a: (i64, u32), b: (i64, u32)) -> (i64, u32) {
    if a.0 < b.0 {
        a
    } else if b.0 < a.0 {
        b
    } else {
        (a.0, a.1 + b.1) // stesso minimo: si sommano le occorrenze
    }
}
// uso: SegGen::new(&coppie, comb_min_occ, (i64::MAX, 0))
// fine:gen

// inizio:occs
/// #occs(i, j, x): ogni nodo contiene una hash map valore -> occorrenze nel suo intervallo.
/// Spazio Theta(n log n); query e update O(log n) attesi.
pub struct OccsTree {
    n: usize,
    a: Vec<i64>,
    t: Vec<HashMap<i64, usize>>,
}
impl OccsTree {
    pub fn new(a: &[i64]) -> Self {
        let n = a.len();
        let mut s = OccsTree { n, a: a.to_vec(), t: vec![HashMap::new(); 4 * n] };
        for i in 0..n {
            s.cambia(1, 0, n - 1, i, a[i], 1); // ogni valore finisce nelle mappe dei suoi log n antenati
        }
        s
    }
    fn cambia(&mut self, u: usize, l: usize, r: usize, i: usize, x: i64, d: isize) {
        let c = self.t[u].entry(x).or_insert(0);
        *c = (*c as isize + d) as usize;
        if *c == 0 {
            self.t[u].remove(&x); // altrimenti le mappe crescono a ogni update
        }
        if l < r {
            let m = (l + r) / 2;
            if i <= m { self.cambia(2 * u, l, m, i, x, d) } else { self.cambia(2 * u + 1, m + 1, r, i, x, d) }
        }
    }
    pub fn set(&mut self, i: usize, x: i64) {
        let vecchio = self.a[i];
        self.cambia(1, 0, self.n - 1, i, vecchio, -1);
        self.cambia(1, 0, self.n - 1, i, x, 1);
        self.a[i] = x;
    }
    pub fn occs(&self, i: usize, j: usize, x: i64) -> usize {
        self.q(1, 0, self.n - 1, i, j, x)
    }
    fn q(&self, u: usize, l: usize, r: usize, i: usize, j: usize, x: i64) -> usize {
        if j < l || r < i {
            return 0;
        }
        if i <= l && r <= j {
            return self.t[u].get(&x).copied().unwrap_or(0); // cerca x nella mappa del nodo
        }
        let m = (l + r) / 2;
        self.q(2 * u, l, m, i, j, x) + self.q(2 * u + 1, m + 1, r, i, j, x)
    }
}
// fine:occs

// inizio:triplette
/// Triplette crescenti i < j < k con A[i] < A[j] < A[k]. Valori già rimappati in 1..=v.
/// Per ogni j: L_j = minori a sinistra, R_j = maggiori a destra; risposta = somma di L_j * R_j.
pub fn triplette(a: &[usize]) -> u64 {
    let v = a.iter().copied().max().unwrap_or(0);
    let mut pre = crate::fenwick::Fenwick::new(v); // conteggi dei valori nel prefisso a[0..j]
    let mut suf = crate::fenwick::Fenwick::new(v); // conteggi dei valori nel suffisso a[j+1..]
    for &x in a {
        suf.add(x, 1);
    }
    let mut tot = 0u64;
    for &x in a {
        suf.add(x, -1); // a[j] esce dal suffisso
        let l = pre.sum(x - 1) as u64; // valori < x a sinistra
        let r = (suf.sum(v) - suf.sum(x)) as u64; // valori > x a destra
        tot += l * r;
        pre.add(x, 1); // a[j] entra nel prefisso
    }
    tot
}
// fine:triplette

// inizio:lazy
/// Range add + range sum con lazy propagation.
pub struct Lazy {
    n: usize,
    t: Vec<i64>,    // somma del nodo: SEMPRE corretta
    lazy: Vec<i64>, // quanto va ancora aggiunto a ogni elemento SOTTO il nodo
}
impl Lazy {
    pub fn new(n: usize) -> Self {
        Lazy { n, t: vec![0; 4 * n], lazy: vec![0; 4 * n] }
    }
    /// applica "+v a ogni elemento" al nodo u che copre len elementi, senza scendere
    fn applica(&mut self, u: usize, len: usize, v: i64) {
        self.t[u] += v * len as i64;
        self.lazy[u] += v; // nota per i discendenti (due update pendenti si compongono sommandoli)
    }
    /// spingi la nota di u ai figli (prima di scendere)
    fn push(&mut self, u: usize, l: usize, r: usize) {
        if self.lazy[u] != 0 {
            let m = (l + r) / 2;
            let v = self.lazy[u];
            self.applica(2 * u, m - l + 1, v);
            self.applica(2 * u + 1, r - m, v);
            self.lazy[u] = 0;
        }
    }
    pub fn range_add(&mut self, i: usize, j: usize, v: i64) {
        self.ra(1, 0, self.n - 1, i, j, v);
    }
    fn ra(&mut self, u: usize, l: usize, r: usize, i: usize, j: usize, v: i64) {
        if j < l || r < i {
            return;
        }
        if i <= l && r <= j {
            self.applica(u, r - l + 1, v); // totale: aggiorna il nodo, lascia la nota, STOP
            return;
        }
        self.push(u, l, r); // parziale: prima spingi la nota, poi scendi
        let m = (l + r) / 2;
        self.ra(2 * u, l, m, i, j, v);
        self.ra(2 * u + 1, m + 1, r, i, j, v);
        self.t[u] = self.t[2 * u] + self.t[2 * u + 1];
    }
    pub fn range_sum(&mut self, i: usize, j: usize) -> i64 {
        self.rs(1, 0, self.n - 1, i, j)
    }
    fn rs(&mut self, u: usize, l: usize, r: usize, i: usize, j: usize) -> i64 {
        if j < l || r < i {
            return 0;
        }
        if i <= l && r <= j {
            return self.t[u];
        }
        self.push(u, l, r); // anche una query spinge: modifica l'albero (&mut self)
        let m = (l + r) / 2;
        self.rs(2 * u, l, m, i, j) + self.rs(2 * u + 1, m + 1, r, i, j)
    }
}
// fine:lazy

// inizio:pers
/// Segment tree PERSISTENTE (path copying). I nodi stanno in un "pool"; un nodo può avere
/// più padri, quindi niente layout 2u / 2u+1: ogni nodo ha gli indici dei figli.
#[derive(Clone, Copy)]
struct Nodo {
    somma: i64,
    sx: usize, // indice del figlio sinistro nel pool
    dx: usize,
}
pub struct Persistente {
    n: usize,
    pool: Vec<Nodo>,
    radici: Vec<usize>, // radici[t] = radice della versione al tempo t
}
impl Persistente {
    pub fn new(a: &[i64]) -> Self {
        let mut p = Persistente { n: a.len(), pool: Vec::new(), radici: Vec::new() };
        let root = p.build(0, a.len() - 1, a);
        p.radici.push(root);
        p
    }
    fn nuovo(&mut self, nodo: Nodo) -> usize {
        self.pool.push(nodo);
        self.pool.len() - 1
    }
    fn build(&mut self, l: usize, r: usize, a: &[i64]) -> usize {
        if l == r {
            return self.nuovo(Nodo { somma: a[l], sx: 0, dx: 0 });
        }
        let m = (l + r) / 2;
        let (sx, dx) = (self.build(l, m, a), self.build(m + 1, r, a));
        let s = self.pool[sx].somma + self.pool[dx].somma;
        self.nuovo(Nodo { somma: s, sx, dx })
    }
    /// A[i] += v sull'ultima versione: copia i log n nodi del cammino, crea un nuovo tempo.
    pub fn add(&mut self, i: usize, v: i64) {
        let ultima = *self.radici.last().unwrap();
        let root = self.add_rec(ultima, 0, self.n - 1, i, v);
        self.radici.push(root);
    }
    fn add_rec(&mut self, u: usize, l: usize, r: usize, i: usize, v: i64) -> usize {
        let mut copia = self.pool[u]; // copia del nodo: il vecchio resta intatto
        copia.somma += v;
        if l < r {
            let m = (l + r) / 2;
            if i <= m {
                copia.sx = self.add_rec(copia.sx, l, m, i, v); // l'altro figlio è condiviso
            } else {
                copia.dx = self.add_rec(copia.dx, m + 1, r, i, v);
            }
        }
        self.nuovo(copia)
    }
    /// somma di A[i..=j] come era al tempo t
    pub fn range_sum(&self, i: usize, j: usize, t: usize) -> i64 {
        self.rs(self.radici[t], 0, self.n - 1, i, j)
    }
    fn rs(&self, u: usize, l: usize, r: usize, i: usize, j: usize) -> i64 {
        if j < l || r < i {
            return 0;
        }
        if i <= l && r <= j {
            return self.pool[u].somma;
        }
        let m = (l + r) / 2;
        self.rs(self.pool[u].sx, l, m, i, j) + self.rs(self.pool[u].dx, m + 1, r, i, j)
    }
}
// fine:pers

// inizio:passato
/// Interrogare il passato: quanti valori di A[i..=j] sono < x? Valori in 0..v.
/// Versione t = conteggi dei valori di A[0..t]. Risposta = versione j+1 meno versione i.
pub fn conta_minori(a: &[usize], v: usize, query: &[(usize, usize, usize)]) -> Vec<i64> {
    let mut p = Persistente::new(&vec![0; v]); // albero indicizzato per VALORE
    for &x in a {
        p.add(x, 1); // versione t+1 = versione t con un'occorrenza in più di a[t]
    }
    query
        .iter()
        .map(|&(i, j, x)| {
            if x == 0 { return 0; }
            p.range_sum(0, x - 1, j + 1) - p.range_sum(0, x - 1, i)
        })
        .collect()
}
// fine:passato

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    #[test]
    fn esempi_lavagna() {
        let mut s = SegTree::new(&[3, 1, -2, 4, 6, 13, 2, 0]);
        assert_eq!(s.range_sum(2, 5), 21);
        s.add(4, 3);
        assert_eq!(s.range_sum(0, 7), 30);
        let s = SegTree::new(&[3, 1, 0, 4, 6, 13, 2, 0]);
        assert_eq!(s.search(22), Some(5));
        assert_eq!(s.search(30), None);
        let a: Vec<(i64, u32)> = [3, 0, 0, 4, 0, 13, 2, 0].iter().map(|&x| (x, 1)).collect();
        let mut g = SegGen::new(&a, comb_min_occ, (i64::MAX, 0));
        assert_eq!(g.query(0, 7), (0, 4));
        assert_eq!(g.query(2, 5), (0, 2));
        g.set(4, (13, 1));
        assert_eq!(g.query(2, 5), (0, 1));
        let mut p = Persistente::new(&[3, 1, -2, 4, 6, 13, 2, 0]);
        p.add(3, 10);
        p.add(7, 20);
        assert_eq!((p.range_sum(0, 7, 0), p.range_sum(0, 7, 1), p.range_sum(0, 7, 2)), (27, 37, 57));
        assert_eq!(triplette(&[5, 1, 3, 1, 4, 6, 2, 1].map(|x| x as usize)), triplette_brute(&[5, 1, 3, 1, 4, 6, 2, 1]));
        assert_eq!(conta_minori(&[5, 1, 3, 1, 4, 7, 2, 1], 8, &[(2, 6, 4)]), vec![3]);
    }
    fn triplette_brute(a: &[i64]) -> u64 {
        let n = a.len();
        let mut c = 0;
        for i in 0..n { for j in i + 1..n { for k in j + 1..n { if a[i] < a[j] && a[j] < a[k] { c += 1 } } } }
        c
    }
    #[test]
    fn random() {
        let mut g = Rng(17);
        for _ in 0..400 {
            let n = 1 + g.below(13) as usize;
            let mut a: Vec<i64> = (0..n).map(|_| g.below(5) as i64).collect();
            let mut st = SegTree::new(&a);
            let mut gn = SegGen::new(&a.iter().map(|&x| (x, 1)).collect::<Vec<_>>(), comb_min_occ, (i64::MAX, 0));
            let mut oc = OccsTree::new(&a);
            let mut lz = Lazy::new(n);
            let mut lz_a = vec![0i64; n];
            let mut pe = Persistente::new(&a);
            let mut storia = vec![a.clone()];
            for _ in 0..15 {
                let (i, j) = (g.below(n as u64) as usize, g.below(n as u64) as usize);
                let (i, j) = (i.min(j), i.max(j));
                let s: i64 = a[i..=j].iter().sum();
                assert_eq!(st.range_sum(i, j), s);
                let m = *a[i..=j].iter().min().unwrap();
                assert_eq!(gn.query(i, j), (m, a[i..=j].iter().filter(|&&x| x == m).count() as u32));
                let x = g.below(5) as i64;
                assert_eq!(oc.occs(i, j, x), a[i..=j].iter().filter(|&&y| y == x).count());
                let target = g.below(15) as i64;
                let mut pref = 0; let mut exp = None;
                for k in 0..n { pref += a[k]; if pref >= target { exp = Some(k); break; } }
                assert_eq!(st.search(target), exp);
                let v = g.below(7) as i64 - 3;
                lz.range_add(i, j, v);
                for k in i..=j { lz_a[k] += v; }
                let (p, q) = (g.below(n as u64) as usize, g.below(n as u64) as usize);
                let (p, q) = (p.min(q), p.max(q));
                assert_eq!(lz.range_sum(p, q), lz_a[p..=q].iter().sum::<i64>());
                let t = g.below(storia.len() as u64) as usize;
                assert_eq!(pe.range_sum(p, q, t), storia[t][p..=q].iter().sum::<i64>());
                // update
                let k = g.below(n as u64) as usize;
                let nv = g.below(5) as i64;
                st.add(k, nv - a[k]);
                pe.add(k, nv - a[k]);
                a[k] = nv;
                gn.set(k, (nv, 1));
                oc.set(k, nv);
                storia.push(a.clone());
            }
            let au: Vec<usize> = a.iter().map(|&x| x as usize + 1).collect();
            assert_eq!(triplette(&au), triplette_brute(&a));
            let qs: Vec<(usize, usize, usize)> = (0..5).map(|_| { let (i, j) = (g.below(n as u64) as usize, g.below(n as u64) as usize); (i.min(j), i.max(j), g.below(7) as usize) }).collect();
            let av: Vec<usize> = a.iter().map(|&x| x as usize).collect();
            let exp: Vec<i64> = qs.iter().map(|&(i, j, x)| av[i..=j].iter().filter(|&&y| y < x).count() as i64).collect();
            assert_eq!(conta_minori(&av, 6, &qs), exp);
        }
    }
}

#[cfg(test)]
mod esempio_lazy {
    use super::*;
    #[test]
    fn note_prof() {
        let a = [5i64, 1, 3, 1, 4, 7, 2, 1];
        let mut l = Lazy::new(8);
        for (i, &x) in a.iter().enumerate() { l.range_add(i, i, x); }
        l.range_add(0, 4, 20);
        assert_eq!(l.range_sum(0, 7), 124);
        assert_eq!(l.range_sum(0, 3), 90);
        assert_eq!(l.range_sum(0, 2), 69);
    }
}
