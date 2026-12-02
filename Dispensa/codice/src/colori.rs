//! Cap. 20: RMQ come mattoncino (L18). Colored range queries in Theta(k) e salti tra inversioni.
use crate::rmq::SparseTable;
use std::collections::HashMap;

// inizio:prev
/// P[p] = posizione precedente con lo stesso colore di a[p], -1 se è la prima. Theta(n) atteso.
pub fn occorrenze_precedenti(a: &[i64]) -> Vec<i64> {
    let mut ultima = HashMap::new();
    // insert restituisce il valore VECCHIO: proprio l'occorrenza precedente
    a.iter().enumerate().map(|(p, &c)| ultima.insert(c, p as i64).unwrap_or(-1)).collect()
}
// fine:prev

// inizio:distinct
/// I colori distinti di a[i..=j] in Theta(k): visita "al volo" l'albero cartesiano di P[i..=j].
/// `st` è una RMQ su P (qui la sparse table; con la soluzione #4 lo spazio è Theta(n)).
pub fn distinti(a: &[i64], p: &[i64], st: &SparseTable, i: usize, j: usize) -> Vec<i64> {
    let mut out = Vec::new();
    visita(a, p, st, i as i64, i as i64, j as i64, &mut out);
    out
}
fn visita(a: &[i64], p: &[i64], st: &SparseTable, i: i64, l: i64, r: i64, out: &mut Vec<i64>) {
    if l > r {
        return; // intervallo vuoto (i64: con usize m - 1 andrebbe in underflow)
    }
    let m = st.rmq(l as usize, r as usize); // radice dell'albero cartesiano di P[l..=r]
    if p[m] >= i {
        return; // nodo "rosso": nessuna prima occorrenza in [l, r]
    }
    out.push(a[m]); // nodo "verde": m è la prima occorrenza del suo colore in [i, j]
    visita(a, p, st, i, l, m as i64 - 1, out);
    visita(a, p, st, i, m as i64 + 1, r, out);
}
// fine:distinct

// inizio:salti
/// Salti tra inversioni (CF 2031D): per ogni i il massimo raggiungibile. I gruppi sono intervalli,
/// separati dai tagli max(a[0..=i]) <= min(a[i+1..]). Scansione da destra, Theta(n).
pub fn massimo_raggiungibile(a: &[u64]) -> Vec<u64> {
    let n = a.len();
    let mut pmax = a.to_vec(); // pmax[i] = max di a[0..=i]
    for i in 1..n {
        pmax[i] = pmax[i].max(pmax[i - 1]);
    }
    let mut ris = vec![0; n];
    let mut smin = u64::MAX; // min di a[i+1..]; vuoto = +inf: dopo l'ultima c'è sempre un taglio
    for i in (0..n).rev() {
        // niente taglio dopo i: stesso gruppo di i+1; taglio: il gruppo finisce qui, il suo max è pmax[i]
        ris[i] = if pmax[i] > smin { ris[i + 1] } else { pmax[i] };
        smin = smin.min(a[i]);
    }
    ris
}
// fine:salti

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::BTreeSet;

    #[test]
    fn esempi() {
        let a = [2, 1, 1, 2, 2, 2, 1, 3];
        let p = occorrenze_precedenti(&a);
        assert_eq!(p, vec![-1, -1, 1, 0, 3, 4, 2, -1]);
        let st = SparseTable::new(&p);
        assert_eq!(distinti(&a, &p, &st, 3, 6), vec![2, 1]);
        assert_eq!(massimo_raggiungibile(&[3, 5, 1, 8, 2, 10, 9, 12, 11]), vec![8, 8, 8, 8, 8, 10, 10, 12, 12]);
        assert_eq!(massimo_raggiungibile(&[5, 3, 9, 4]), vec![9; 4]);
    }

    #[test]
    fn casuali() {
        let mut r = Rng(2020);
        for n in 1..40 {
            let a: Vec<i64> = (0..n).map(|_| r.below(5) as i64).collect();
            let p = occorrenze_precedenti(&a);
            let st = SparseTable::new(&p);
            for i in 0..n {
                for j in i..n {
                    let d = distinti(&a, &p, &st, i, j);
                    let s: BTreeSet<i64> = d.iter().copied().collect();
                    assert_eq!(s.len(), d.len());
                    assert_eq!(s, a[i..=j].iter().copied().collect());
                }
            }
            // salti: confronto con le componenti del grafo delle inversioni (forza bruta)
            let b: Vec<u64> = (0..n).map(|_| r.below(8)).collect();
            let mut comp: Vec<usize> = (0..n).collect();
            for _ in 0..n {
                for x in 0..n {
                    for y in x + 1..n {
                        if b[x] > b[y] {
                            let m = comp[x].min(comp[y]);
                            comp[x] = m;
                            comp[y] = m;
                        }
                    }
                }
            }
            let atteso: Vec<u64> = (0..n).map(|x| (0..n).filter(|&y| comp[y] == comp[x]).map(|y| b[y]).max().unwrap()).collect();
            assert_eq!(massimo_raggiungibile(&b), atteso, "b={b:?}");
        }
    }
}
