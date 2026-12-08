//! [claude] Cammino più lungo / più corto da una sorgente su un DAG con i nodi in ordine topologico
//! (ogni arco u -> v ha v > u). Si visitano i nodi da sinistra a destra e si rilassano gli archi uscenti.

pub type Graph = Vec<Vec<(usize, i64)>>;

pub fn longest(adj: &Graph, src: usize) -> Vec<Option<i64>> {
    relax(adj, src, |old, new| new > old)
}

pub fn shortest(adj: &Graph, src: usize) -> Vec<Option<i64>> {
    relax(adj, src, |old, new| new < old)
}

fn relax(adj: &Graph, src: usize, better: impl Fn(i64, i64) -> bool) -> Vec<Option<i64>> {
    let mut d = vec![None; adj.len()];
    d[src] = Some(0);
    for u in src..adj.len() {
        let Some(du) = d[u] else { continue };
        for &(v, c) in &adj[u] {
            assert!(v > u, "nodi non in ordine topologico");
            if d[v].is_none_or(|dv| better(dv, du + c)) {
                d[v] = Some(du + c);
            }
        }
    }
    d
}

pub fn edges(adj: &Graph) -> usize {
    adj.iter().map(Vec::len).sum()
}
