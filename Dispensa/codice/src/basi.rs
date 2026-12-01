//! Cap. 1-4 (L1-L5): leaders, Kadane, numero mancante, sliding window maxima,
//! trapping rain water, elemento duplicato e Floyd.
use std::collections::{BTreeMap, BinaryHeap, VecDeque};

// inizio:leaders
/// Leaders: gli elementi maggiori di tutti quelli alla loro destra. Theta(n), da destra.
pub fn leaders(a: &[i64]) -> Vec<i64> {
    let mut out = Vec::new();
    let mut max_dx = i64::MIN; // massimo visto finora, scorrendo da destra
    for &x in a.iter().rev() {
        if x > max_dx {
            out.push(x);
            max_dx = x;
        }
    }
    out.reverse(); // nell'ordine dell'array
    out
}
// fine:leaders

// inizio:kadane
/// Kadane: somma massima di un sottoarray non vuoto. Theta(n), O(1).
pub fn kadane(a: &[i64]) -> i64 {
    let mut best = a[0];
    let mut cur = a[0]; // la miglior somma di un sottoarray che FINISCE nella posizione corrente
    for &x in &a[1..] {
        cur = x.max(cur + x); // o estendo il precedente, o riparto da x
        best = best.max(cur);
    }
    best
}
// fine:kadane

// inizio:mancante
/// Numero mancante: a contiene n numeri distinti di {0, ..., n}; quale manca? XOR, niente overflow.
pub fn mancante(a: &[u64]) -> u64 {
    let n = a.len() as u64;
    let mut x = 0;
    for i in 0..=n {
        x ^= i; // 0 ^ 1 ^ ... ^ n
    }
    for &v in a {
        x ^= v; // ogni valore presente si cancella con se stesso
    }
    x
}
// fine:mancante

// inizio:swm_heap
/// Sliding window maxima con max-heap e cancellazione PIGRA. Theta(n log n).
pub fn swm_heap(a: &[i64], k: usize) -> Vec<i64> {
    let mut heap: BinaryHeap<(i64, usize)> = BinaryHeap::new(); // (valore, posizione)
    let mut out = Vec::new();
    for i in 0..a.len() {
        heap.push((a[i], i));
        if i + 1 >= k {
            // il massimo è fuori dalla finestra [i+1-k, i]? Buttalo: non servirà mai più
            while heap.peek().unwrap().1 + k <= i {
                heap.pop();
            }
            out.push(heap.peek().unwrap().0);
        }
    }
    out
}
// fine:swm_heap

// inizio:swm_bst
/// Con un BST (multinsieme): inserisci il nuovo, togli chi esce, chiedi il massimo. Theta(n log k).
pub fn swm_bst(a: &[i64], k: usize) -> Vec<i64> {
    let mut m: BTreeMap<i64, usize> = BTreeMap::new(); // valore -> quante volte è nella finestra
    let mut out = Vec::new();
    for i in 0..a.len() {
        *m.entry(a[i]).or_insert(0) += 1;
        if i >= k {
            let c = m.get_mut(&a[i - k]).unwrap(); // a[i-k] esce
            *c -= 1;
            if *c == 0 {
                m.remove(&a[i - k]);
            }
        }
        if i + 1 >= k {
            out.push(*m.keys().next_back().unwrap()); // la chiave più grande
        }
    }
    out
}
// fine:swm_bst

// inizio:swm_deque
/// Con una deque di posizioni: Theta(n). Dalla testa alla coda i valori sono decrescenti
/// e la deque contiene esattamente i "right leaders" della finestra.
pub fn swm_deque(a: &[i64], k: usize) -> Vec<i64> {
    let mut q: VecDeque<usize> = VecDeque::new();
    let mut out = Vec::new();
    for i in 0..a.len() {
        // testa: togli chi è uscito dalla finestra
        while let Some(&h) = q.front() {
            if h + k <= i { q.pop_front(); } else { break; }
        }
        // coda: chi è <= a[i] non sarà più il massimo (a[i] è più nuovo e almeno grande)
        while let Some(&t) = q.back() {
            if a[t] <= a[i] { q.pop_back(); } else { break; }
        }
        q.push_back(i);
        if i + 1 >= k {
            out.push(a[*q.front().unwrap()]); // la testa è il massimo
        }
    }
    out
}
// fine:swm_deque

// inizio:trw
/// Trapping rain water: sopra la posizione i ci sono min(max a sinistra, max a destra) - h[i].
/// Versione a due puntatori: Theta(n) tempo, O(1) spazio.
pub fn trapping_rain_water(h: &[i64]) -> i64 {
    if h.is_empty() {
        return 0;
    }
    let (mut l, mut r) = (0, h.len() - 1);
    let (mut ml, mut mr) = (0, 0); // max di h[..=l] e di h[r..]
    let mut acqua = 0;
    while l <= r {
        ml = ml.max(h[l]);
        mr = mr.max(h[r]);
        if ml <= mr {
            // il max a destra di l è almeno mr >= ml: sopra l l'acqua arriva esattamente a ml
            acqua += ml - h[l];
            l += 1;
        } else {
            acqua += mr - h[r];
            if r == 0 { break; }
            r -= 1;
        }
    }
    acqua
}
// fine:trw

// inizio:dup_bit
/// Duplicato in A[0..=n] con valori in 0..n, sola lettura, O(1) spazio, Theta(n log n):
/// dimezza l'intervallo di valori [lo, hi) che contiene sicuramente un duplicato.
pub fn duplicato_bit(a: &[usize]) -> usize {
    let (mut lo, mut hi) = (0, a.len() - 1); // valori possibili: [lo, hi)
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        let quanti = a.iter().filter(|&&x| lo <= x && x < mid).count();
        if quanti > mid - lo {
            hi = mid; // più elementi che valori in [lo, mid): piccionaia, il duplicato è lì
        } else {
            lo = mid;
        }
    }
    lo
}
// fine:dup_bit

// inizio:floyd
/// Duplicato con Floyd: A come lista implicita (posizione -> A[posizione]), partendo da n.
/// Nessuno punta a n (valori < n): il cammino entra in un ciclo, e l'inizio del ciclo
/// (una cella con due frecce entranti) è un duplicato. Theta(n), O(1), A intatto.
pub fn duplicato_floyd(a: &[usize]) -> usize {
    let n = a.len() - 1;
    let (mut s, mut f) = (n, n);
    loop {
        s = a[s]; // lento: 1 passo
        f = a[a[f]]; // veloce: 2 passi
        if s == f {
            break; // fase 1: si incontrano dentro il ciclo
        }
    }
    f = n; // fase 2: il veloce riparte dall'inizio, a velocità 1
    while s != f {
        s = a[s];
        f = a[f];
    }
    s // si incontrano all'inizio del ciclo
}
// fine:floyd

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    #[test]
    fn esempi() {
        assert_eq!(leaders(&[16, 17, 4, 3, 5, 2]), vec![17, 5, 2]);
        assert_eq!(kadane(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]), 6);
        assert_eq!(mancante(&[3, 0, 1]), 2);
        let a = [1, 2, 3, 1, 4, 5, 2, 3, 1];
        assert_eq!(swm_deque(&a, 3), vec![3, 3, 4, 5, 5, 5, 3]);
        assert_eq!(trapping_rain_water(&[6, 2, 0, 4, 0, 1, 0, 5, 0, 3]), 26);
        let d = [1, 3, 5, 6, 5, 2, 0, 4, 7];
        assert_eq!(duplicato_bit(&d), 5);
        assert_eq!(duplicato_floyd(&d), 5);
    }
    #[test]
    fn random() {
        let mut g = Rng(55);
        for _ in 0..3000 {
            let n = 1 + g.below(12) as usize;
            let a: Vec<i64> = (0..n).map(|_| g.below(11) as i64 - 5).collect();
            let mut best = i64::MIN;
            for i in 0..n { for j in i..n { best = best.max(a[i..=j].iter().sum()); } }
            assert_eq!(kadane(&a), best);
            let k = 1 + g.below(n as u64) as usize;
            let exp: Vec<i64> = (0..=n - k).map(|i| *a[i..i + k].iter().max().unwrap()).collect();
            assert_eq!(swm_heap(&a, k), exp);
            assert_eq!(swm_bst(&a, k), exp);
            assert_eq!(swm_deque(&a, k), exp);
            let h: Vec<i64> = a.iter().map(|x| x + 5).collect();
            let w: i64 = (0..n).map(|i| (h[..=i].iter().max().unwrap().min(h[i..].iter().max().unwrap())) - h[i]).sum();
            assert_eq!(trapping_rain_water(&h), w);
            let lead: Vec<i64> = (0..n).filter(|&i| a[i + 1..].iter().all(|&y| y < a[i])).map(|i| a[i]).collect();
            assert_eq!(leaders(&a), lead);
            // duplicati: n+1 valori in 0..n
            let m = 1 + g.below(10) as usize;
            let d: Vec<usize> = (0..=m).map(|_| g.below(m as u64) as usize).collect();
            let cnt = |v: usize| d.iter().filter(|&&x| x == v).count();
            assert!(cnt(duplicato_bit(&d)) >= 2, "{d:?}");
            assert!(cnt(duplicato_floyd(&d)) >= 2, "{d:?}");
            let mut perm: Vec<u64> = (0..=m as u64).collect();
            let tolto = g.below(m as u64 + 1);
            perm.retain(|&x| x != tolto);
            assert_eq!(mancante(&perm), tolto);
        }
    }
}
