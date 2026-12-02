//! [claude] Cammino minimo / massimo da una sorgente in un DAG i cui nodi sono GIÀ in ordine
//! topologico (ogni arco va da u a v > u). Come Dijkstra, ma senza heap: si visitano i nodi da
//! sinistra a destra e si "rilassano" gli archi uscenti. Θ(|V| + |E|). Pesi negativi ammessi.

/// `adj[u]` = archi (v, costo) uscenti da u, con v > u. `None` = non raggiungibile.
pub fn shortest(adj: &[Vec<(usize, i64)>], src: usize) -> Vec<Option<i64>> {
    relax_all(adj, src, |old, new| new < old)
}

/// Uguale, partendo da -infinito e prendendo il max: il cammino più LUNGO, difficile su un grafo
/// generico, è facile su un DAG.
pub fn longest(adj: &[Vec<(usize, i64)>], src: usize) -> Vec<Option<i64>> {
    relax_all(adj, src, |old, new| new > old)
}

fn relax_all(adj: &[Vec<(usize, i64)>], src: usize, better: impl Fn(i64, i64) -> bool) -> Vec<Option<i64>> {
    let mut d: Vec<Option<i64>> = vec![None; adj.len()];
    d[src] = Some(0);
    for u in src..adj.len() {
        let Some(du) = d[u] else { continue };
        for &(v, c) in &adj[u] {
            debug_assert!(v > u, "i nodi devono essere in ordine topologico");
            if d[v].is_none_or(|dv| better(dv, du + c)) {
                d[v] = Some(du + c);
            }
        }
    }
    d
}

/// Il DAG della lavagna (L19, 94:00): nodi 0..=5, sorgente 0.
pub fn board_dag() -> Vec<Vec<(usize, i64)>> {
    vec![
        vec![(1, 5), (2, 3)],
        vec![(2, 2), (3, 6)],
        vec![(3, 7), (4, 4), (5, 2)],
        vec![(4, -1), (5, 1)],
        vec![(5, -2)],
        vec![],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_example() {
        let g = board_dag();
        let s: Vec<i64> = shortest(&g, 0).into_iter().map(Option::unwrap).collect();
        let l: Vec<i64> = longest(&g, 0).into_iter().map(Option::unwrap).collect();
        assert_eq!(s, vec![0, 5, 3, 10, 7, 5]);
        assert_eq!(l, vec![0, 5, 7, 14, 13, 15]);
    }

    fn all_paths(g: &[Vec<(usize, i64)>], u: usize, cost: i64, out: &mut Vec<Vec<i64>>) {
        out[u].push(cost);
        for &(v, c) in &g[u] {
            all_paths(g, v, cost + c, out);
        }
    }

    #[test]
    fn random_dags_vs_all_paths() {
        let mut s = 7u64;
        let mut rnd = |m: u64| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s % m };
        for n in 1..10 {
            for _ in 0..30 {
                let mut g: Vec<Vec<(usize, i64)>> = vec![Vec::new(); n];
                for u in 0..n {
                    for v in u + 1..n {
                        if rnd(3) == 0 {
                            g[u].push((v, rnd(21) as i64 - 10));
                        }
                    }
                }
                let mut paths = vec![Vec::new(); n];
                all_paths(&g, 0, 0, &mut paths);
                let (sh, lo) = (shortest(&g, 0), longest(&g, 0));
                for v in 0..n {
                    assert_eq!(sh[v], paths[v].iter().copied().min());
                    assert_eq!(lo[v], paths[v].iter().copied().max());
                }
            }
        }
    }
}
