//! Cap. 17 "Mo's algorithm" (L15).

// inizio:mo
/// Mo's algorithm: query OFFLINE [l, r] (0-based, inclusi) su un array STATICO.
/// `add`/`remove` aggiornano la risposta quando un elemento entra/esce dalla finestra.
/// Theta((n + q) sqrt(n)) chiamate di add/remove.
pub fn mo<S>(
    n: usize,
    query: &[(usize, usize)],
    stato: &mut S,
    add: impl Fn(&mut S, usize),
    remove: impl Fn(&mut S, usize),
    risposta: impl Fn(&S) -> i64,
) -> Vec<i64> {
    let blocco = (n as f64).sqrt().ceil().max(1.0) as usize;
    let mut ordine: Vec<usize> = (0..query.len()).collect();
    // il cuore di Mo: raggruppa per blocco dell'inizio, e nel gruppo ordina per fine
    ordine.sort_by_key(|&q| (query[q].0 / blocco, query[q].1));
    let mut ris = vec![0; query.len()];
    let (mut cl, mut cr) = (0usize, 0usize); // finestra corrente [cl, cr): vuota
    for q in ordine {
        let (l, r) = (query[q].0, query[q].1 + 1); // [l, r)
        while cl > l { cl -= 1; add(stato, cl); }      // allarga a sinistra
        while cr < r { add(stato, cr); cr += 1; }      // allarga a destra
        while cl < l { remove(stato, cl); cl += 1; }   // restringi a sinistra
        while cr > r { cr -= 1; remove(stato, cr); }   // restringi a destra
        ris[q] = risposta(stato); // le risposte tornano nell'ordine originale
    }
    ris
}
// fine:mo

// inizio:three
/// Three or More: quanti colori compaiono almeno 3 volte in A[l..=r]?
pub fn three_or_more(a: &[usize], query: &[(usize, usize)]) -> Vec<i64> {
    struct Stato<'a> { a: &'a [usize], cont: Vec<usize>, ris: i64 }
    let colori = a.iter().copied().max().unwrap_or(0) + 1;
    let mut s = Stato { a, cont: vec![0; colori], ris: 0 };
    mo(a.len(), query, &mut s,
        |s, i| {
            let c = s.a[i];
            s.cont[c] += 1;
            if s.cont[c] == 3 { s.ris += 1; } // è appena diventato "almeno 3"
        },
        |s, i| {
            let c = s.a[i];
            s.cont[c] -= 1;
            if s.cont[c] == 2 { s.ris -= 1; } // non è più "almeno 3"
        },
        |s| s.ris)
}
// fine:three

// inizio:powerful
/// Powerful Array (CF 86D): somma su e distinti di e * K_e^2. Valori in 0..=max.
pub fn powerful_array(a: &[usize], query: &[(usize, usize)]) -> Vec<i64> {
    struct Stato<'a> { a: &'a [usize], k: Vec<i64>, ris: i64 }
    let max = a.iter().copied().max().unwrap_or(0);
    let mut s = Stato { a, k: vec![0; max + 1], ris: 0 };
    // K -> K+1 cambia e*K^2 in e*(K+1)^2: differenza e*(2K+1). Al contrario: -e*(2K-1).
    mo(a.len(), query, &mut s,
        |s, i| { let e = s.a[i]; s.ris += e as i64 * (2 * s.k[e] + 1); s.k[e] += 1; },
        |s, i| { let e = s.a[i]; s.ris -= e as i64 * (2 * s.k[e] - 1); s.k[e] -= 1; },
        |s| s.ris)
}
// fine:powerful

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    #[test]
    fn esempi_e_random() {
        let a = [3, 1, 3, 0, 3, 1, 1, 0, 3, 1, 0, 0];
        assert_eq!(three_or_more(&a, &[(0, 5), (1, 9), (6, 10)]), vec![1, 2, 0]);
        assert_eq!(powerful_array(&[2, 1, 3, 2, 2, 2, 1, 4], &[(1, 6)]), vec![25]);
        let mut g = Rng(31);
        for _ in 0..500 {
            let n = 1 + g.below(15) as usize;
            let a: Vec<usize> = (0..n).map(|_| g.below(4) as usize).collect();
            let qs: Vec<(usize, usize)> = (0..8).map(|_| { let (i, j) = (g.below(n as u64) as usize, g.below(n as u64) as usize); (i.min(j), i.max(j)) }).collect();
            let e3: Vec<i64> = qs.iter().map(|&(l, r)| (0..4).filter(|&c| a[l..=r].iter().filter(|&&x| x == c).count() >= 3).count() as i64).collect();
            let ep: Vec<i64> = qs.iter().map(|&(l, r)| (0..4).map(|c| { let k = a[l..=r].iter().filter(|&&x| x == c).count() as i64; c as i64 * k * k }).sum()).collect();
            assert_eq!(three_or_more(&a, &qs), e3);
            assert_eq!(powerful_array(&a, &qs), ep);
        }
    }
}
