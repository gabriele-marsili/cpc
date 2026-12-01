//! Cap. 11 "Fenwick tree" e cap. 12 "Applicazioni" (L10-L13).

// inizio:ft
/// Fenwick tree (BIT), posizioni 1..=n come alla lavagna. h[0] è la radice finta.
pub struct Fenwick {
    h: Vec<i64>,
}

impl Fenwick {
    pub fn new(n: usize) -> Self {
        Fenwick { h: vec![0; n + 1] }
    }
    pub fn len(&self) -> usize {
        self.h.len() - 1
    }
    /// bit meno significativo acceso: i & (-i) in complemento a due
    fn lsb(i: usize) -> usize {
        i & i.wrapping_neg()
    }
    /// Sum(i) = A[1] + ... + A[i]: sali verso la radice togliendo il bit più basso
    pub fn sum(&self, mut i: usize) -> i64 {
        let mut s = 0;
        while i != 0 {
            s += self.h[i];
            i -= Self::lsb(i); // padre
        }
        s
    }
    /// Add(i, v): A[i] += v. Aggiorna i nodi il cui intervallo contiene i
    pub fn add(&mut self, mut i: usize, v: i64) {
        while i <= self.len() {
            self.h[i] += v;
            i += Self::lsb(i); // fratello destro (mio o di un antenato)
        }
    }
    /// RangeSum(i, j) = A[i] + ... + A[j]
    pub fn range_sum(&self, i: usize, j: usize) -> i64 {
        self.sum(j) - self.sum(i - 1)
    }
}
// fine:ft

// inizio:inv_merge
/// Inversioni con il mergesort: ordina a e restituisce il numero di coppie i < j con a[i] > a[j].
pub fn inversioni_merge(a: &mut Vec<i64>) -> u64 {
    let n = a.len();
    if n <= 1 {
        return 0;
    }
    let mut dx = a.split_off(n / 2); // a = metà sinistra, dx = metà destra
    let mut inv = inversioni_merge(a) + inversioni_merge(&mut dx);
    let mut out = Vec::with_capacity(n);
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < dx.len() {
        if j == dx.len() || (i < a.len() && a[i] <= dx[j]) {
            out.push(a[i]); // dalla sinistra: nessuna inversione
            i += 1;
        } else {
            out.push(dx[j]); // dalla destra: è minore di tutti i rimasti a sinistra
            inv += (a.len() - i) as u64;
            j += 1;
        }
    }
    *a = out;
    inv
}
// fine:inv_merge

// inizio:inv_ft
/// Inversioni con il Fenwick tree sulle FREQUENZE DEI VALORI (valori in 1..=max).
pub fn inversioni_fenwick(a: &[usize]) -> u64 {
    let max = a.iter().copied().max().unwrap_or(0);
    let mut f = Fenwick::new(max);
    let mut inv = 0u64;
    for &x in a {
        // quanti valori > x ho già visto (cioè a sinistra di x)?
        inv += (f.sum(max) - f.sum(x)) as u64;
        f.add(x, 1);
    }
    inv
}
// fine:inv_ft

// inizio:remap
/// Remapping: ogni valore diventa il suo rango tra i valori distinti, 1..=k.
/// Conserva l'ordine relativo, quindi le inversioni (e molte altre risposte) non cambiano.
pub fn remap(a: &[i64]) -> Vec<usize> {
    let mut v = a.to_vec();
    v.sort_unstable();
    v.dedup();
    a.iter().map(|x| v.binary_search(x).unwrap() + 1).collect()
}
// fine:remap

// inizio:nested
/// Nested Segments (CF 652D): per ogni segmento [l, r] quanti segmenti contiene.
/// Estremi tutti distinti. Theta(n log n).
pub fn nested_segments(seg: &[(i64, i64)]) -> Vec<usize> {
    let n = seg.len();
    // 1. remapping dei 2n estremi in 1..=2n
    let estremi: Vec<i64> = seg.iter().flat_map(|&(l, r)| [l, r]).collect();
    let rk = remap(&estremi);
    let (l, r): (Vec<usize>, Vec<usize>) = (0..n).map(|i| (rk[2 * i], rk[2 * i + 1])).unzip();
    // 2. un 1 all'inizio di ogni segmento
    let mut ft = Fenwick::new(2 * n);
    for i in 0..n {
        ft.add(l[i], 1);
    }
    // 3. per fine DECRESCENTE: conta gli inizi dentro [l, r], poi togli il proprio 1
    let mut ordine: Vec<usize> = (0..n).collect();
    ordine.sort_by_key(|&i| std::cmp::Reverse(r[i]));
    let mut ris = vec![0; n];
    for i in ordine {
        ris[i] = (ft.range_sum(l[i], r[i]) - 1) as usize; // -1: il mio inizio
        ft.add(l[i], -1); // chi viene dopo finisce prima di r[i]: non mi deve contare
    }
    ris
}
// fine:nested

// inizio:update
/// Update the Array (SPOJ UPDATEIT): range update + access. Fenwick sulle "differenze".
pub struct UpdateArray {
    ft: Fenwick, // A[i] = somma dei V[k] con k <= i
}
impl UpdateArray {
    pub fn new(n: usize) -> Self {
        UpdateArray { ft: Fenwick::new(n) }
    }
    pub fn range_update(&mut self, i: usize, j: usize, v: i64) {
        self.ft.add(i, v); // da i in poi +v ...
        if j < self.ft.len() {
            self.ft.add(j + 1, -v); // ... e da j+1 in poi lo annullo
        }
    }
    pub fn access(&self, i: usize) -> i64 {
        self.ft.sum(i)
    }
}
// fine:update

// inizio:rangeupd
/// Prefix sums con range update (versione della lavagna, L13):
/// Sum(p) = p * FT1.Access(p) - Err.Access(p).
pub struct RangeUpdate {
    ft1: UpdateArray, // la somma dei v degli aggiornamenti che coprono p
    err: UpdateArray, // l'errore che si commette moltiplicando per p
    n: usize,
}
impl RangeUpdate {
    pub fn new(n: usize) -> Self {
        RangeUpdate { ft1: UpdateArray::new(n), err: UpdateArray::new(n), n }
    }
    pub fn range_update(&mut self, i: usize, j: usize, v: i64) {
        self.ft1.range_update(i, j, v);
        self.err.range_update(i, j, v * (i as i64 - 1)); // dentro: errore v(i-1)
        if j < self.n {
            self.err.range_update(j + 1, self.n, -v * (j - i + 1) as i64); // dopo: -v(j-i+1)
        }
    }
    pub fn sum(&self, p: usize) -> i64 {
        p as i64 * self.ft1.access(p) - self.err.access(p)
    }
}
// fine:rangeupd

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    #[test]
    fn fenwick_esempio() {
        let a = [3, 2, -1, 5, 7, -3, 2, 1];
        let mut f = Fenwick::new(8);
        for (i, &x) in a.iter().enumerate() { f.add(i + 1, x); }
        assert_eq!(f.h, vec![0, 3, 5, -1, 9, 7, 4, 2, 16]);
        assert_eq!(f.sum(7), 15);
        assert_eq!(inversioni_fenwick(&[3, 2, 1, 6, 5, 4]), 6);
        assert_eq!(inversioni_fenwick(&[3, 2, 1, 6, 5, 4, 3, 2]), 14);
        assert_eq!(remap(&[1, 150, 1_000_000, 155, 6, 8]), vec![1, 4, 6, 5, 2, 3]);
        assert_eq!(nested_segments(&[(1, 5), (2, 10), (3, 4), (6, 8), (7, 11), (9, 12)]), vec![1, 2, 0, 0, 0, 0]);
        let mut ra = RangeUpdate::new(8);
        ra.range_update(2, 7, 10);
        ra.range_update(4, 7, 5);
        assert_eq!(ra.sum(6), 65);
    }
    #[test]
    fn random() {
        let mut g = Rng(13);
        for _ in 0..1000 {
            let n = 1 + g.below(12) as usize;
            let a: Vec<i64> = (0..n).map(|_| g.below(6) as i64 + 1).collect();
            let mut b = 0u64;
            for i in 0..n { for j in i + 1..n { if a[i] > a[j] { b += 1 } } }
            assert_eq!(inversioni_merge(&mut a.clone()), b);
            let au: Vec<usize> = a.iter().map(|&x| x as usize).collect();
            assert_eq!(inversioni_fenwick(&au), b);
            assert_eq!(inversioni_fenwick(&remap(&a.iter().map(|x| x * 1_000_003).collect::<Vec<_>>())), b);
            // nested: estremi distinti
            let mut pts: Vec<i64> = (0..2 * n as i64).collect();
            for i in 0..pts.len() { let j = g.below(pts.len() as u64) as usize; pts.swap(i, j); }
            let seg: Vec<(i64, i64)> = (0..n).map(|i| (pts[2 * i].min(pts[2 * i + 1]), pts[2 * i].max(pts[2 * i + 1]))).collect();
            let exp: Vec<usize> = seg.iter().map(|&(l, r)| seg.iter().filter(|&&(l2, r2)| l < l2 && r2 < r).count()).collect();
            assert_eq!(nested_segments(&seg), exp);
            // range update
            let mut ru = RangeUpdate::new(n);
            let mut ua = UpdateArray::new(n);
            let mut arr = vec![0i64; n + 1];
            for _ in 0..10 {
                let (i, j) = (1 + g.below(n as u64) as usize, 1 + g.below(n as u64) as usize);
                let (i, j) = (i.min(j), i.max(j));
                let v = g.below(9) as i64 - 4;
                ru.range_update(i, j, v);
                ua.range_update(i, j, v);
                for k in i..=j { arr[k] += v; }
                for p in 1..=n {
                    assert_eq!(ru.sum(p), arr[1..=p].iter().sum::<i64>());
                    assert_eq!(ua.access(p), arr[p]);
                }
            }
        }
    }
}
