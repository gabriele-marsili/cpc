//! [claude] Snakes and Ladders (slide di L20, dato come esercizio): caselle 1..=30, dado 1..6,
//! una scala porta su, un serpente giù. Numero minimo di lanci da 1 a 30 (scegliendo sempre il numero).
//! Il prof lo presenta come "variante del cammino minimo su un DAG" e dice di supporre che non ci siano
//! cicli; ma i serpenti tornano indietro, quindi il grafo dei lanci NON è aciclico. Con archi tutti di
//! costo 1 basta una BFS: Θ(6 n).

use std::collections::VecDeque;

/// `jump[s] = t`: arrivando in s si finisce in t (scala se t > s, serpente se t < s).
pub fn min_throws(n: usize, jump: &[(usize, usize)]) -> Option<usize> {
    let mut to: Vec<usize> = (0..=n).collect();
    for &(s, t) in jump {
        to[s] = t;
    }
    let mut dist = vec![usize::MAX; n + 1];
    let start = to[1];
    dist[start] = 0;
    let mut q = VecDeque::from([start]);
    while let Some(u) = q.pop_front() {
        if u == n {
            return Some(dist[u]);
        }
        for d in 1..=6 {
            if u + d > n {
                break; // qui si assume che oltre l'ultima casella non si vada (nessun rimbalzo)
            }
            let v = to[u + d];
            if dist[v] == usize::MAX {
                dist[v] = dist[u] + 1;
                q.push_back(v);
            }
        }
    }
    None
}

/// La tabella della slide (letta dal disegno): scale 3->22, 5->8, 11->26, 20->29; serpenti 27->1, 21->9, 17->4, 19->7.
pub const BOARD: [(usize, usize); 8] = [(3, 22), (5, 8), (11, 26), (20, 29), (27, 1), (21, 9), (17, 4), (19, 7)];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_of_the_slide() {
        // 1 -(2)-> 3 = scala -> 22 -(4)-> 26 -(4)-> 30
        assert_eq!(min_throws(30, &BOARD), Some(3));
        assert_eq!(min_throws(30, &[]), Some(5)); // senza niente: ceil(29 / 6)
    }
}
