//! [claude] Rod cutting come cammino più LUNGO su un DAG (lavagna L20, 28:30-34:30).
//! Nodi 0..=n = "punto della sbarra" (0 = inizio, n = fine). Arco i -> j (j > i) = vendo un pezzo
//! lungo j - i, peso p[j - i]. Cammini 0 -> n <-> modi di tagliare (biiezione); ricavo = somma dei pesi.
//! Archi: n(n+1)/2 → Θ(n²), come la DP di L19 (è la stessa computazione, vista come grafo).

use crate::dag::{longest, Graph};

pub fn build(p: &[u64], n: usize) -> Graph {
    (0..=n).map(|i| (i + 1..=n).map(|j| (j, p[j - i] as i64)).collect()).collect()
}

pub fn best_revenue(p: &[u64], n: usize) -> u64 {
    longest(&build(p, n), 0)[n].unwrap() as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dag::edges;

    const P: [u64; 9] = [0, 1, 5, 8, 9, 10, 17, 17, 20];

    fn dp(p: &[u64], n: usize) -> u64 {
        let mut r = vec![0u64; n + 1];
        for i in 1..=n {
            r[i] = (1..=i).map(|l| r[i - l] + p[l]).max().unwrap();
        }
        r[n]
    }

    #[test]
    fn board_n4_and_table_of_l19() {
        let g = build(&P, 4);
        assert_eq!(edges(&g), 10); // 4 + 3 + 2 + 1
        assert_eq!(g[2], vec![(3, 1), (4, 5)]); // l'arco 2 -> 4 pesa p_{4-2} = p_2
        assert_eq!(best_revenue(&P, 4), 10);
        let r: Vec<u64> = (0..=8).map(|n| best_revenue(&P, n)).collect();
        assert_eq!(r, vec![0, 1, 5, 8, 10, 13, 17, 18, 22]);
    }

    #[test]
    fn same_as_the_dp() {
        let mut s = 3u64;
        for n in 1..20 {
            let p: Vec<u64> = (0..=n).map(|l| if l == 0 { 0 } else { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s % 40 }).collect();
            assert_eq!(best_revenue(&p, n), dp(&p, n));
            assert_eq!(edges(&build(&p, n)), n * (n + 1) / 2);
        }
    }
}
