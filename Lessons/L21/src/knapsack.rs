//! [claude] 0/1 knapsack. n oggetti (peso w_i, valore v_i), capacità C; ogni oggetto preso o no.
//! K(i, j) = miglior valore con i primi i oggetti e capacità j:
//!   0                                        se i == 0 o j == 0
//!   K(i-1, j)                                se w_i > j (l'oggetto i non entra)
//!   max(K(i-1, j), K(i-1, j - w_i) + v_i)    altrimenti (lo lascio / lo prendo)
//! Θ(nC) tempo: PSEUDO-polinomiale (C è un numero, scritto in log C bit). Il problema è NP-hard.

pub fn table(w: &[usize], v: &[u64], c: usize) -> Vec<Vec<u64>> {
    let n = w.len();
    let mut k = vec![vec![0u64; c + 1]; n + 1];
    for i in 1..=n {
        for j in 0..=c {
            k[i][j] = k[i - 1][j]; // non prendo i
            if w[i - 1] <= j {
                k[i][j] = k[i][j].max(k[i - 1][j - w[i - 1]] + v[i - 1]); // prendo i: riga SOPRA
            }
        }
    }
    k
}

/// Gli oggetti scelti (indici da 1, come nella slide), ricostruiti all'indietro.
pub fn chosen(w: &[usize], v: &[u64], c: usize) -> Vec<usize> {
    let k = table(w, v, c);
    let (mut j, mut out) = (c, Vec::new());
    for i in (1..=w.len()).rev() {
        if k[i][j] != k[i - 1][j] {
            out.push(i);
            j -= w[i - 1];
        }
    }
    out.reverse();
    out
}

/// Una riga sola, capacità da DESTRA a sinistra: così k[j - w] è ancora quello della riga precedente
/// (da sinistra a destra l'oggetto verrebbe preso più volte: diventa il knapsack illimitato).
pub fn one_row(w: &[usize], v: &[u64], c: usize) -> u64 {
    let mut k = vec![0u64; c + 1];
    for i in 0..w.len() {
        for j in (w[i]..=c).rev() {
            k[j] = k[j].max(k[j - w[i]] + v[i]);
        }
    }
    k[c]
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: [usize; 4] = [1, 3, 4, 5];
    const V: [u64; 4] = [1, 4, 5, 7];

    #[test]
    fn slide_example() {
        let k = table(&W, &V, 7);
        assert_eq!(k[4][7], 9);
        assert_eq!(k[1], vec![0, 1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(k[2], vec![0, 1, 1, 4, 5, 5, 5, 5]);
        assert_eq!(k[3], vec![0, 1, 1, 4, 5, 6, 6, 9]);
        assert_eq!(k[4], vec![0, 1, 1, 4, 5, 7, 8, 9]);
        assert_eq!(chosen(&W, &V, 7), vec![2, 3]); // 3 + 4 = 7, valore 4 + 5 = 9
        assert_eq!(one_row(&W, &V, 7), 9);
        // l'altra candidata delle tue note: oggetti 1 e 4, peso 6, valore 8
        assert_eq!(V[0] + V[3], 8);
    }

    #[test]
    fn random_vs_brute() {
        let mut s = 7u64;
        for n in 0..12 {
            for _ in 0..10 {
                let mut r = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s };
                let w: Vec<usize> = (0..n).map(|_| 1 + (r() % 8) as usize).collect();
                let v: Vec<u64> = (0..n).map(|_| r() % 20).collect();
                let c = (r() % 25) as usize;
                let brute = (0u32..1 << n)
                    .filter(|&m| (0..n).filter(|&i| m >> i & 1 == 1).map(|i| w[i]).sum::<usize>() <= c)
                    .map(|m| (0..n).filter(|&i| m >> i & 1 == 1).map(|i| v[i]).sum::<u64>())
                    .max()
                    .unwrap();
                assert_eq!(table(&w, &v, c)[n][c], brute);
                assert_eq!(one_row(&w, &v, c), brute);
                let ch = chosen(&w, &v, c);
                assert!(ch.iter().map(|&i| w[i - 1]).sum::<usize>() <= c);
                assert_eq!(ch.iter().map(|&i| v[i - 1]).sum::<u64>(), brute);
            }
        }
    }
}
