//! [claude] Knapsack frazionario: di un oggetto si può prendere una frazione f in [0,1] (peso f·w, valore f·v).
//! Greedy: ordina per v/w decrescente, prendi interi finché entrano, dell'ultimo solo la frazione che entra.
//! Θ(n log n) per l'ordinamento. Tutti gli oggetti presi sono interi tranne al più uno.
//! Il valore è un limite superiore per lo 0/1 knapsack con gli stessi dati.

pub fn best(w: &[f64], v: &[f64], c: f64) -> f64 {
    let mut idx: Vec<usize> = (0..w.len()).collect();
    idx.sort_by(|&a, &b| (v[b] / w[b]).total_cmp(&(v[a] / w[a])));
    let (mut left, mut tot) = (c, 0.0);
    for i in idx {
        if left <= 0.0 {
            break;
        }
        let f = (left / w[i]).min(1.0);
        tot += f * v[i];
        left -= f * w[i];
    }
    tot
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slide_example() {
        // v/w: 1, 1.33, 1.25, 1.4 -> oggetto 4 intero (5, 7), poi 2/3 dell'oggetto 2 (2, 8/3)
        let r = best(&[1.0, 3.0, 4.0, 5.0], &[1.0, 4.0, 5.0, 7.0], 7.0);
        assert!((r - (7.0 + 8.0 / 3.0)).abs() < 1e-9);
        assert!(r >= 9.0); // limite superiore dello 0/1 (9)
    }
}
