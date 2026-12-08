//! [claude] Facebook Robber (lavagna L20, 35:30-54:20): case in fila, r[i] >= 0 euro, mai due adiacenti.
//!
//! DAG della lezione: un nodo per casa (1..=n) + sorgente finta 0 + destinazione finta n+1.
//! Il peso di un arco è il valore della casa in cui si ARRIVA (così anche la prima casa del cammino conta:
//! è per questo che serve la sorgente finta). Arco i -> j se j >= i + 2 (mai due adiacenti); 0 -> ogni casa;
//! ogni casa -> destinazione con peso 0. Cammino più lungo 0 -> n+1 = bottino massimo.
//! - completo: Θ(n²) archi;
//! - potato: da i bastano gli archi verso i+2 e i+3. Un arco i -> k con k >= i+4 è dominato dal cammino
//!   i -> i+2 -> k (ammesso, perché k >= (i+2)+2), che raccoglie in più r[i+2] >= 0. 2 archi per nodo: Θ(n).
//!   (Una domanda a lezione: con pesi negativi la potatura non vale più; qui i soldi sono >= 0.)

use crate::dag::{edges, longest, Graph};

/// `pruned = false`: tutti gli archi i -> j con j >= i + 2; `true`: solo i -> i+2 e i -> i+3.
pub fn build(r: &[u64], pruned: bool) -> Graph {
    let n = r.len();
    let dest = n + 1;
    let mut g: Graph = vec![Vec::new(); n + 2];
    for h in 1..=n {
        g[0].push((h, r[h - 1] as i64)); // sorgente finta -> ogni casa (dal punto di vista del DAG potato bastano 1 e 2)
        g[h].push((dest, 0));
        let last = if pruned { (h + 3).min(n) } else { n };
        for j in h + 2..=last {
            g[h].push((j, r[j - 1] as i64));
        }
    }
    if n == 0 {
        g[0].push((dest, 0));
    }
    g
}

pub fn best(r: &[u64], pruned: bool) -> u64 {
    let g = build(r, pruned);
    longest(&g, 0)[r.len() + 1].unwrap() as u64
}

/// La ricorrenza: R(i) = max(R(i-1), R(i-2) + r[i]) — la casa i la lascio o la prendo (e allora non la i-1).
pub fn recurrence(r: &[u64]) -> u64 {
    let (mut prev2, mut prev1) = (0u64, 0u64); // R(i-2), R(i-1)
    for &x in r {
        (prev2, prev1) = (prev1, prev1.max(prev2 + x));
    }
    prev1
}

pub fn count_edges(r: &[u64], pruned: bool) -> usize {
    edges(&build(r, pruned))
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: [u64; 7] = [2, 7, 9, 3, 1, 5, 8];

    fn brute(r: &[u64]) -> u64 {
        let n = r.len();
        (0u32..1 << n).filter(|&s| s & (s >> 1) == 0).map(|s| (0..n).filter(|&i| s >> i & 1 == 1).map(|i| r[i]).sum()).max().unwrap()
    }

    #[test]
    fn board_example() {
        assert_eq!(brute(&R), 20); // 2 + 9 + 1 + 8
        assert_eq!(best(&R, false), 20);
        assert_eq!(best(&R, true), 20);
        assert_eq!(recurrence(&R), 20);
    }

    #[test]
    fn edges_quadratic_vs_linear() {
        let r = vec![1u64; 1000];
        assert!(count_edges(&r, false) > 400_000);
        assert!(count_edges(&r, true) <= 4 * 1000);
    }

    #[test]
    fn random_vs_brute() {
        let mut s = 11u64;
        for n in 0..16 {
            for _ in 0..20 {
                let r: Vec<u64> = (0..n).map(|_| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s % 20 }).collect();
                let want = brute(&r);
                assert_eq!(best(&r, false), want);
                assert_eq!(best(&r, true), want);
                assert_eq!(recurrence(&r), want);
            }
        }
    }
}
