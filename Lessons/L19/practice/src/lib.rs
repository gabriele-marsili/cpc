//! L19 (30/11/2026) — Programmazione dinamica: Fibonacci, conteggi, rod cutting, cammini su DAG.
//!
//! Esercizi: sostituisci ogni todo!() con la tua implementazione.
//! Test: cargo test -p practice_l19   (un esercizio: cargo test -p practice_l19 e81)

#![allow(unused_variables)] // le tracce con todo!() non usano i parametri

#[cfg(test)]
mod util;

/// E78 — Fibonacci modulo m in O(log n) moltiplicazioni con la potenza della matrice [[1,1],[1,0]]
/// (A^n = [[F(n+1), F(n)], [F(n), F(n-1)]]), potenza per quadrati successivi SENZA ricorsione
/// (scorri i bit di n). Obiettivo: O(log n). Rust: `[[u64; 2]; 2]`, prodotti in `u128` prima del modulo.
pub fn e78_fib_mod(n: u64, m: u64) -> u64 {
    todo!()
}

/// E79 — Due conteggi con la stessa ricorrenza e casi base diversi, in O(n) tempo e O(1) spazio:
/// (a) stringhe binarie di lunghezza n senza due ZERI consecutivi; (b) tassellazioni di una 2×n con
/// domino 1×2. Per n = 0 restituisci 1 (la stringa vuota / la tassellazione vuota).
/// Rust: assegnazione a tupla `(a, b) = (b, a + b)`.
pub fn e79_no_two_zeros(n: usize) -> u64 {
    todo!()
}
pub fn e79_domino(n: usize) -> u64 {
    todo!()
}

/// E80 — Rod cutting bottom-up CON i tagli: restituisci (ricavo massimo, lunghezze dei pezzi).
/// p[l] = prezzo di un pezzo lungo l (p[0] non usato). Obiettivo: Θ(n^2).
/// Attenzione al caso in cui tutti i prezzi valgono 0: la ricostruzione non deve andare in loop.
pub fn e80_rod_with_cuts(p: &[u64], n: usize) -> (u64, Vec<usize>) {
    todo!()
}

/// E81 — IL COMPITO DEL PROF: rod cutting come cammino più LUNGO su un DAG. Costruisci
/// esplicitamente il grafo (nodi, archi, pesi: decidi tu quali!) e restituiscilo come liste di
/// adiacenza in ordine topologico (`adj[u]` = (v, peso) con v > u); poi `e81_longest` calcola il
/// cammino più lungo dalla sorgente 0 visitando i nodi da sinistra a destra (Θ(|V| + |E|)).
/// Il test controlla che `e81_longest(&e81_rod_dag(p, n))[n] == ricavo ottimo`.
/// Domanda da farti dopo: quanti archi ha il grafo? Che cosa diventa "rendere più veloce la DP"?
pub fn e81_rod_dag(p: &[u64], n: usize) -> Vec<Vec<(usize, i64)>> {
    todo!()
}
pub fn e81_longest(adj: &[Vec<(usize, i64)>]) -> Vec<i64> {
    todo!()
}

/// E82 — IL SECONDO COMPITO DEL PROF: Facebook Robber. Case in fila, la casa i contiene r[i] euro;
/// non si possono rapinare due case adiacenti. Massimo bottino. Come chiede il prof: (1) scrivi la
/// ricorrenza; (2) migliorala; (3) rifallo come cammino più lungo su un DAG e ragiona su quali archi servono.
/// Obiettivo finale: Θ(n) tempo e O(1) spazio. Esempio della lavagna: [2,7,9,3,1,5,8].
pub fn e82_robber(r: &[u64]) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Rng;

    #[test]
    fn e78_small_and_big() {
        let f = [0u64, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55];
        for n in 0..=10 {
            assert_eq!(e78_fib_mod(n as u64, 1_000_000_007), f[n]);
        }
        let p = 1_000_000_007u64;
        let (mut a, mut b) = (0u64, 1u64);
        for n in 0..5000u64 {
            assert_eq!(e78_fib_mod(n, p), a);
            (a, b) = (b, (a + b) % p);
        }
        assert_eq!(e78_fib_mod(93, u64::MAX), 12200160415121876738);
        assert_eq!(e78_fib_mod(5, 1), 0);
    }

    #[test]
    fn e79_counts() {
        assert_eq!(e79_no_two_zeros(3), 5); // 010 011 101 110 111
        assert_eq!((e79_domino(1), e79_domino(2), e79_domino(3)), (1, 2, 3));
        for n in 0..16usize {
            let brute = (0u64..1 << n).filter(|&s| (0..n.saturating_sub(1)).all(|i| (s >> i) & 3 != 0)).count() as u64;
            assert_eq!(e79_no_two_zeros(n), brute, "n={n}");
        }
        assert_eq!(e79_domino(10), 89);
        assert_eq!(e79_domino(0), 1);
    }

    fn rod_brute(p: &[u64], n: usize) -> u64 {
        if n == 0 { 0 } else { (1..=n).map(|l| p[l] + rod_brute(p, n - l)).max().unwrap() }
    }

    const P: [u64; 9] = [0, 1, 5, 8, 9, 10, 17, 17, 20];

    #[test]
    fn e80_board() {
        let (v, cuts) = e80_rod_with_cuts(&P, 8);
        assert_eq!(v, 22);
        assert_eq!(cuts.iter().sum::<usize>(), 8);
        assert_eq!(cuts.iter().map(|&l| P[l]).sum::<u64>(), 22);
        assert_eq!(e80_rod_with_cuts(&[0, 0, 0, 0], 3).0, 0);
        assert_eq!(e80_rod_with_cuts(&[0, 0, 0, 0], 3).1.iter().sum::<usize>(), 3);
    }

    #[test]
    fn e80_e81_random() {
        let mut r = Rng(80);
        for n in 1..12 {
            for _ in 0..20 {
                let p: Vec<u64> = (0..=n).map(|l| if l == 0 { 0 } else { r.below(25) as u64 }).collect();
                let want = rod_brute(&p, n);
                let (v, cuts) = e80_rod_with_cuts(&p, n);
                assert_eq!(v, want);
                assert_eq!(cuts.iter().sum::<usize>(), n);
                assert_eq!(cuts.iter().map(|&l| p[l]).sum::<u64>(), want);
                let g = e81_rod_dag(&p, n);
                for (u, out) in g.iter().enumerate() {
                    assert!(out.iter().all(|&(v, _)| v > u), "archi solo in avanti");
                }
                assert_eq!(e81_longest(&g)[n], want as i64, "p={p:?}");
            }
        }
    }

    #[test]
    fn e82_robber_examples() {
        // lavagna: 2 7 9 3 1 5 8 -> il massimo è 20 (2 + 9 + 1 + 8)
        assert_eq!(e82_robber(&[2, 7, 9, 3, 1, 5, 8]), 20);
        assert_eq!(e82_robber(&[]), 0);
        assert_eq!(e82_robber(&[5]), 5);
        let mut r = Rng(82);
        for n in 0..16 {
            for _ in 0..10 {
                let a: Vec<u64> = (0..n).map(|_| r.below(20) as u64).collect();
                let brute = (0u32..1 << n)
                    .filter(|&s| s & (s >> 1) == 0)
                    .map(|s| (0..n).filter(|&i| s >> i & 1 == 1).map(|i| a[i]).sum::<u64>())
                    .max()
                    .unwrap();
                assert_eq!(e82_robber(&a), brute, "a={a:?}");
            }
        }
    }
}
