//! [claude] Rappresentazioni succinte della FORMA di un albero (L17, 23/11/2026).
//! Scritto da me sulla base della lezione e degli appunti di Octech (non è codice del prof).
//!
//! L'albero è dato come vettore di figli: `children[v]` = figli di `v` da sinistra a destra,
//! radice = 0. Per gli alberi binari uso `Bin { left, right }`.
//!
//! - BP (balanced parentheses): visita in profondità, "(" entrando, ")" uscendo: 2 bit per nodo.
//! - LOUDS: visita per livelli, il grado d di ogni nodo in unario come d zeri seguiti da un 1
//!   (convenzione degli appunti di Octech: 1 -> 0 figli, 01 -> 1, 001 -> 2): 2n - 1 bit... + 1
//!   (vedi `louds_len`).
//! - "2 bit per nodo" per alberi binari (osservazione negli appunti di Octech): per livelli,
//!   ogni nodo scrive (ha figlio sinistro, ha figlio destro).

/// Albero ordinato: figli di ogni nodo, radice 0.
pub type Ordered = Vec<Vec<usize>>;

/// Codifica BP: true = "(", false = ")".
pub fn bp_encode(t: &Ordered) -> Vec<bool> {
    fn go(t: &Ordered, v: usize, out: &mut Vec<bool>) {
        out.push(true);
        for &c in &t[v] {
            go(t, c, out);
        }
        out.push(false);
    }
    let mut out = Vec::with_capacity(2 * t.len());
    if !t.is_empty() {
        go(t, 0, &mut out);
    }
    out
}

/// Decodifica BP: "(" = nuovo figlio del nodo corrente, ")" = torna al padre.
/// I nodi sono numerati in pre-ordine.
pub fn bp_decode(bits: &[bool]) -> Ordered {
    let mut t: Ordered = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    for &b in bits {
        if b {
            let v = t.len();
            t.push(Vec::new());
            if let Some(&p) = stack.last() {
                t[p].push(v);
            }
            stack.push(v);
        } else {
            stack.pop();
        }
    }
    t
}

pub fn bp_to_string(bits: &[bool]) -> String {
    bits.iter().map(|&b| if b { '(' } else { ')' }).collect()
}

/// Codifica LOUDS: per livelli (BFS), per ogni nodo d zeri e poi un 1.
pub fn louds_encode(t: &Ordered) -> Vec<bool> {
    let mut out = Vec::new();
    let mut q = std::collections::VecDeque::from([0usize]);
    while let Some(v) = q.pop_front() {
        for &c in &t[v] {
            out.push(false);
            q.push_back(c);
        }
        out.push(true);
    }
    out
}

/// Decodifica LOUDS: leggo i gradi in ordine BFS; ogni nuovo nodo va nel primo "posto libero"
/// (il primo arco ancora senza nodo), come detto a lezione. Nodi numerati in ordine BFS.
pub fn louds_decode(bits: &[bool]) -> Ordered {
    let mut degrees = Vec::new();
    let mut d = 0;
    for &b in bits {
        if b {
            degrees.push(d);
            d = 0;
        } else {
            d += 1;
        }
    }
    let n = degrees.len();
    let mut t: Ordered = vec![Vec::new(); n];
    let mut next = 1; // prossimo id libero (BFS)
    for v in 0..n {
        for _ in 0..degrees[v] {
            t[v].push(next);
            next += 1;
        }
    }
    t
}

/// Lunghezza della codifica LOUDS: n uni (uno per nodo) + n-1 zeri (uno per arco) = 2n - 1 bit.
pub fn louds_len(n: usize) -> usize {
    if n == 0 { 0 } else { 2 * n - 1 }
}

pub fn bits_to_string(bits: &[bool]) -> String {
    bits.iter().map(|&b| if b { '1' } else { '0' }).collect()
}

/// Albero binario: per ogni nodo (figlio sinistro, figlio destro); radice 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bin {
    pub left: Vec<Option<usize>>,
    pub right: Vec<Option<usize>>,
}

/// "2 bit per nodo" per alberi binari, per livelli: (ha sinistro, ha destro).
/// 00 foglia, 10 solo sinistro, 01 solo destro, 11 entrambi.
pub fn bin2_encode(t: &Bin) -> Vec<bool> {
    let mut out = Vec::new();
    let mut q = std::collections::VecDeque::from([0usize]);
    while let Some(v) = q.pop_front() {
        out.push(t.left[v].is_some());
        out.push(t.right[v].is_some());
        if let Some(l) = t.left[v] { q.push_back(l); }
        if let Some(r) = t.right[v] { q.push_back(r); }
    }
    out
}

pub fn bin2_decode(bits: &[bool]) -> Bin {
    let n = bits.len() / 2;
    let mut t = Bin { left: vec![None; n], right: vec![None; n] };
    let mut next = 1;
    for v in 0..n {
        if bits[2 * v] { t.left[v] = Some(next); next += 1; }
        if bits[2 * v + 1] { t.right[v] = Some(next); next += 1; }
    }
    t
}

/// Albero binario -> albero ordinato (perde sinistra/destra se c'è un solo figlio).
pub fn bin_to_ordered(t: &Bin) -> Ordered {
    (0..t.left.len()).map(|v| t.left[v].into_iter().chain(t.right[v]).collect()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// L'albero della lavagna (34:00) negli appunti di Octech: radice con 2 figli A, B;
    /// A con 2 figli C, D; B con 1 figlio E; C con 1 figlio F (numerazione BFS).
    fn board_tree() -> Ordered {
        vec![vec![1, 2], vec![3, 4], vec![5], vec![6], vec![], vec![], vec![]]
    }

    #[test]
    fn louds_of_the_board_tree() {
        let t = board_tree();
        let s = bits_to_string(&louds_encode(&t));
        assert_eq!(s, "0010010101111"); // 001 001 01 01 1 1 1
        assert_eq!(s.len(), louds_len(7));
        assert_eq!(louds_decode(&louds_encode(&t)), t);
    }

    #[test]
    fn two_bits_per_node_of_octech_notes() {
        // 11 11 10 10 00 00 00 (B e C con un solo figlio a SINISTRA, come assunto negli appunti)
        let b = Bin {
            left: vec![Some(1), Some(3), Some(5), Some(6), None, None, None],
            right: vec![Some(2), Some(4), None, None, None, None, None],
        };
        assert_eq!(bits_to_string(&bin2_encode(&b)), "11111010000000");
        assert_eq!(bin2_decode(&bin2_encode(&b)), b);
        assert_eq!(bin_to_ordered(&b), board_tree());
    }

    #[test]
    fn bp_roundtrip_and_left_right_lost() {
        let t = board_tree();
        let bp = bp_encode(&t);
        assert_eq!(bp.len(), 2 * t.len());
        // pre-ordine: le etichette cambiano, la forma no
        assert_eq!(bp_encode(&bp_decode(&bp)), bp);
        // un solo figlio: sinistro o destro danno la stessa stringa "(())"
        let only_left = Bin { left: vec![Some(1), None], right: vec![None, None] };
        let only_right = Bin { left: vec![None, None], right: vec![Some(1), None] };
        assert_eq!(bp_to_string(&bp_encode(&bin_to_ordered(&only_left))), "(())");
        assert_eq!(bp_encode(&bin_to_ordered(&only_left)), bp_encode(&bin_to_ordered(&only_right)));
        // la codifica a 2 bit invece li distingue
        assert_ne!(bin2_encode(&only_left), bin2_encode(&only_right));
    }

    #[test]
    fn louds_roundtrip_random_trees() {
        let mut s = 99u64;
        for n in 1..80 {
            // padre casuale fra i nodi precedenti -> numerazione qualsiasi; la rinumero in BFS
            let mut t: Ordered = vec![Vec::new(); n];
            for v in 1..n {
                s ^= s << 13; s ^= s >> 7; s ^= s << 17;
                let p = (s % v as u64) as usize;
                t[p].push(v);
            }
            let bits = louds_encode(&t);
            assert_eq!(bits.len(), louds_len(n));
            let back = louds_decode(&bits);
            assert_eq!(louds_encode(&back), bits);
            assert_eq!(bp_encode(&back), bp_encode(&bp_decode(&bp_encode(&t))));
        }
    }
}
