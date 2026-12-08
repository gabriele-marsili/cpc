//! Cap. 23: DP (3) — knapsack 0/1 e varianti (L21, provvisorio: dalle note).

// inizio:knapsack
/// 0/1 knapsack: k[i][j] = miglior valore con i primi i oggetti e capacità j. Theta(nC), pseudo-polinomiale.
pub fn knapsack(w: &[usize], v: &[u64], c: usize) -> u64 {
    let n = w.len();
    let mut k = vec![vec![0u64; c + 1]; n + 1]; // riga 0: nessun oggetto -> 0
    for i in 1..=n {
        for j in 0..=c {
            k[i][j] = k[i - 1][j]; // non prendo l'oggetto i
            if w[i - 1] <= j {
                // lo prendo: v_i + il meglio dei primi i-1 con la capacità che resta (riga SOPRA: una volta sola)
                k[i][j] = k[i][j].max(k[i - 1][j - w[i - 1]] + v[i - 1]);
            }
        }
    }
    k[n][c]
}
// fine:knapsack

// inizio:subsetsum
/// Subset sum: m[i][x] = "con i primi i numeri si ottiene somma x?". Stessa tabella, booleani. Theta(nV).
pub fn subset_sum(s: &[usize], obiettivo: usize) -> bool {
    let mut m = vec![vec![false; obiettivo + 1]; s.len() + 1];
    m[0][0] = true; // la somma 0 con nessun numero
    for i in 1..=s.len() {
        for x in 0..=obiettivo {
            m[i][x] = m[i - 1][x] || (x >= s[i - 1] && m[i - 1][x - s[i - 1]]);
        }
    }
    m[s.len()][obiettivo]
}
// fine:subsetsum

// inizio:coins
/// Coin change: in quanti modi si fanno k euro, ogni moneta usabile più volte.
/// m[i][x] = m[i-1][x] (non uso la moneta i) + m[i][x - c_i] (la uso: STESSA riga, posso riusarla).
pub fn coin_change(monete: &[usize], k: usize) -> u64 {
    let n = monete.len();
    let mut m = vec![vec![0u64; k + 1]; n + 1];
    m[0][0] = 1;
    for i in 1..=n {
        for x in 0..=k {
            m[i][x] = m[i - 1][x] + if x >= monete[i - 1] { m[i][x - monete[i - 1]] } else { 0 };
        }
    }
    m[n][k]
}
// fine:coins

// inizio:fractional
/// Knapsack frazionario: greedy sul rapporto v/w; tutti interi tranne al più l'ultimo. Theta(n log n).
pub fn fractional(w: &[f64], v: &[f64], c: f64) -> f64 {
    let mut ordine: Vec<usize> = (0..w.len()).collect();
    ordine.sort_by(|&a, &b| (v[b] / w[b]).total_cmp(&(v[a] / w[a]))); // rapporto decrescente
    let (mut resto, mut tot) = (c, 0.0);
    for i in ordine {
        let f = (resto / w[i]).min(1.0); // 1 se entra tutto, altrimenti la frazione che entra
        if f <= 0.0 {
            break;
        }
        tot += f * v[i];
        resto -= f * w[i];
    }
    tot
}
// fine:fractional

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn esempi_delle_slide() {
        assert_eq!(knapsack(&[1, 3, 4, 5], &[1, 4, 5, 7], 7), 9);
        assert!(subset_sum(&[3, 2, 5, 1], 6));
        assert_eq!(coin_change(&[1, 2, 5, 10], 10), 11);
        assert!((fractional(&[1.0, 3.0, 4.0, 5.0], &[1.0, 4.0, 5.0, 7.0], 7.0) - (7.0 + 8.0 / 3.0)).abs() < 1e-9);
    }

    #[test]
    fn casuali() {
        let mut r = Rng(2323);
        for n in 0..11usize {
            let w: Vec<usize> = (0..n).map(|_| 1 + r.below(7) as usize).collect();
            let v: Vec<u64> = (0..n).map(|_| r.below(20)).collect();
            for c in 0..20 {
                let sotto = |m: u32| (0..n).filter(move |&i| m >> i & 1 == 1);
                let best = (0u32..1 << n).filter(|&m| sotto(m).map(|i| w[i]).sum::<usize>() <= c).map(|m| sotto(m).map(|i| v[i]).sum::<u64>()).max().unwrap();
                assert_eq!(knapsack(&w, &v, c), best);
                assert_eq!(subset_sum(&w, c), (0u32..1 << n).any(|m| sotto(m).map(|i| w[i]).sum::<usize>() == c));
            }
        }
        // coin change contro la forza bruta ricorsiva
        fn brute(c: &[usize], k: usize) -> u64 {
            match c.split_first() {
                None => (k == 0) as u64,
                Some((&f, rest)) => (0..=k / f).map(|t| brute(rest, k - t * f)).sum(),
            }
        }
        for k in 0..30 {
            assert_eq!(coin_change(&[2, 3, 7], k), brute(&[2, 3, 7], k));
        }
    }
}
