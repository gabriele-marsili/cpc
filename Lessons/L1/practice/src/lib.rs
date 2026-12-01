//! L1 (16/09) — Introduzione. Problemi dalla pagina del corso:
//! Leaders in array, Kadane's algorithm, Missing number in array.
//!
//! Esercizi: sostituisci ogni todo!() con la tua implementazione.
//! Test: cargo test -p practice_l1   (un esercizio: cargo test -p practice_l1 e07)

#![allow(unused_variables)] // le tracce con todo!() non usano i parametri

#[cfg(test)]
mod util;

/// E01 — Leaders in array.
/// Un elemento è un *leader* se è strettamente maggiore di tutti gli elementi alla sua destra
/// (l'ultimo elemento è sempre un leader). Restituisci i leader nell'ordine in cui compaiono.
/// Esempio: [16, 17, 4, 3, 5, 2] -> [17, 5, 2]
/// Obiettivo: Θ(n) tempo, una sola scansione (da destra).
/// Rust: iteratori al contrario (`.iter().rev()`), `Vec::reverse`.
pub fn leaders(a: &[i32]) -> Vec<i32> {
    if a.is_empty() {
        return Vec::new();
    }

    let mut r = Vec::new();
    let mut max_so_far = i32::MIN;

    for &el in a.iter().rev() {
        // Se r è vuoto prendiamo sempre il primo elemento a destra (l'ultimo dell'array),
        // altrimenti controlliamo se è strettamente maggiore del massimo visto finora.
        if r.is_empty() || el > max_so_far {
            max_so_far = el;
            r.push(el);
        }
    }

    r.reverse();
    r
}

/// E02 — Kadane: somma massima di un sottoarray contiguo NON vuoto.
/// Esempio: [-2, 1, -3, 4, -1, 2, 1, -5, 4] -> 6  (il sottoarray [4, -1, 2, 1])
/// Obiettivo: Θ(n) tempo, O(1) spazio. Attenzione al caso con tutti numeri negativi.
/// LeetCode: https://leetcode.com/problems/maximum-subarray/
pub fn max_subarray(a: &[i64]) -> i64 {
    let mut current_sum = a[0];
    let mut max_sum = a[0];

    for &el in &a[1..] {
        current_sum = (current_sum + el).max(el); //somma corrrente = somma di last sum + current el se aumenta, altriment curr el 
        max_sum = max_sum.max(current_sum); //mantengo la massima somma trovata fino ad ora 
    }

    max_sum
}

/// E03 — Missing number. `a` contiene n numeri DISTINTI presi da {0, 1, ..., n}:
/// ne manca esattamente uno, trovalo.
/// Esempio: [3, 0, 1] -> 2
/// Obiettivo: Θ(n) tempo, O(1) spazio (somma attesa meno somma, oppure XOR).
/// Rust: attenzione all'overflow se usi la somma (usa u64 o lo XOR).
pub fn missing_number(a: &[u32]) -> u32 {
    let n = a.len() as u32;
    let mut xor_all = 0;

    for i in 0..=n {
        xor_all ^= i;
    }
    for &el in a {
        xor_all ^= el;
    }

    xor_all
}

pub fn missing_number_2(a:&[u32]) -> u32 { //usando somma attesa
    let n = a.len() as u32;
    let mut expected_s = 0;
    for i in 1..n {
        expected_s += n
    }

    for el in a {
        expected_s -= el
    }

    expected_s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Rng;

    #[test]
    fn e01_leaders() {
        assert_eq!(leaders(&[16, 17, 4, 3, 5, 2]), vec![17, 5, 2]);
        assert_eq!(leaders(&[1, 2, 3]), vec![3]);
        assert_eq!(leaders(&[3, 3]), vec![3]); // "strettamente maggiore"
        assert_eq!(leaders(&[]), Vec::<i32>::new());
    }

    #[test]
    fn e02_max_subarray() {
        assert_eq!(max_subarray(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]), 6);
        assert_eq!(max_subarray(&[-3, -1, -2]), -1);
        assert_eq!(max_subarray(&[5]), 5);
        let mut rng = Rng(1);
        for _ in 0..500 {
            let n = 1 + rng.below(30);
            let a: Vec<i64> = (0..n).map(|_| rng.below(21) as i64 - 10).collect();
            let brute = (0..n)
                .flat_map(|i| (i..n).map(move |j| (i, j)))
                .map(|(i, j)| a[i..=j].iter().sum::<i64>())
                .max()
                .unwrap();
            assert_eq!(max_subarray(&a), brute, "{a:?}");
        }
    }

    #[test]
    fn e03_missing_number() {
        assert_eq!(missing_number(&[3, 0, 1]), 2);
        assert_eq!(missing_number(&[0]), 1);
        assert_eq!(missing_number(&[1]), 0);
        let mut rng = Rng(2);
        for _ in 0..200 {
            let n = 1 + rng.below(50);
            let mut p: Vec<u32> = rng
                .permutation(n + 1)
                .into_iter()
                .map(|x| x as u32)
                .collect();
            let missing = p.pop().unwrap();
            assert_eq!(missing_number(&p), missing);
        }
    }
}
