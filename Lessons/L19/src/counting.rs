//! [claude] Due problemi di conteggio della lezione, con la stessa ricorrenza di Fibonacci ma casi base diversi.

/// Stringhe binarie di lunghezza n SENZA due zeri consecutivi.
/// Si guarda l'ultimo bit: se è 1, prima c'è una stringa valida qualsiasi di lunghezza n-1;
/// se è 0, il bit prima DEVE essere 1 ("1 0") e prima ancora una valida di lunghezza n-2.
/// M(n) = M(n-1) + M(n-2), M(1) = 2, M(2) = 3 (M(0) = 1: la stringa vuota) → M(n) = F(n+2).
pub fn no_two_zeros(n: usize) -> u64 {
    let (mut a, mut b) = (1u64, 2u64); // M(0), M(1)
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}

pub fn no_two_zeros_brute(n: usize) -> u64 {
    (0u64..1 << n).filter(|&s| (0..n.saturating_sub(1)).all(|i| (s >> i) & 3 != 0)).count() as u64
}

/// Tutte le stringhe binarie: B(n) = 2 B(n-1), B(1) = 2 → 2^n ("we rediscovered something very well known").
pub fn all_strings(n: u32) -> u64 {
    if n == 0 { 1 } else { 2 * all_strings(n - 1) }
}

/// Tassellazioni di una scacchiera 2×n con domino 1×2. L'ultima colonna è coperta da un domino
/// verticale (resta 2×(n-1)) o da due orizzontali impilati (resta 2×(n-2)).
/// W(n) = W(n-1) + W(n-2), W(1) = 1, W(2) = 2 → W(n) = F(n+1).
pub fn domino_tilings(n: usize) -> u64 {
    let (mut a, mut b) = (1u64, 1u64); // W(0), W(1)
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}

/// Forza bruta: riempi la prima cella libera (colonna per colonna, dall'alto) in tutti i modi.
pub fn domino_tilings_brute(n: usize) -> u64 {
    fn go(cells: &mut Vec<[bool; 2]>, n: usize) -> u64 {
        let Some(p) = (0..2 * n).find(|&p| !cells[p / 2][p % 2]) else { return 1 };
        let (c, r) = (p / 2, p % 2);
        let mut tot = 0;
        if r == 0 && !cells[c][1] {
            cells[c] = [true, true];
            tot += go(cells, n);
            cells[c] = [false, false];
        }
        if c + 1 < n && !cells[c + 1][r] {
            cells[c][r] = true;
            cells[c + 1][r] = true;
            tot += go(cells, n);
            cells[c][r] = false;
            cells[c + 1][r] = false;
        }
        tot
    }
    go(&mut vec![[false; 2]; n], n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fib::two_vars;

    #[test]
    fn example_of_the_board_n3() {
        // 010, 011, 101, 110, 111
        assert_eq!(no_two_zeros(3), 5);
        assert_eq!(no_two_zeros_brute(3), 5);
        assert_eq!((no_two_zeros(1), no_two_zeros(2)), (2, 3));
    }

    #[test]
    fn same_recurrence_different_base_cases() {
        for n in 1..20 {
            assert_eq!(no_two_zeros(n), no_two_zeros_brute(n));
            assert_eq!(no_two_zeros(n), two_vars(n + 2));
            assert_eq!(domino_tilings(n), domino_tilings_brute(n));
            assert_eq!(domino_tilings(n), two_vars(n + 1));
            assert_eq!(all_strings(n as u32), 1 << n);
        }
        assert_eq!((domino_tilings(1), domino_tilings(2)), (1, 2));
    }
}
