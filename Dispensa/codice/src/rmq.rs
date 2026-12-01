//! Cap. 18-19: RMQ statico (L16, L17). Le query restituiscono la POSIZIONE del minimo
//! (la più a sinistra a parità di valore).

fn migliore(a: &[i64], p: usize, q: usize) -> usize {
    if a[q] < a[p] { q } else { p } // a parità vince p (quello a sinistra, se p < q)
}

// inizio:full
/// Soluzione #1: tutte le risposte. T[i][j] = RMQ(i, j). Theta(n^2) tempo e spazio, query O(1).
pub fn tabella_completa(a: &[i64]) -> Vec<Vec<usize>> {
    let n = a.len();
    let mut t = vec![vec![0usize; n]; n];
    for i in 0..n {
        t[i][i] = i;
        for j in i + 1..n {
            t[i][j] = migliore(a, t[i][j - 1], j); // riga per riga: estendi la fine di 1
        }
    }
    t
}
// fine:full

// inizio:sparse
/// Soluzione #2: sparse table. t[k][i] = RMQ(i, i + 2^k - 1). Theta(n log n), query O(1).
pub struct SparseTable {
    a: Vec<i64>,
    t: Vec<Vec<usize>>,
}
impl SparseTable {
    pub fn new(a: &[i64]) -> Self {
        let n = a.len();
        let mut t = vec![(0..n).collect::<Vec<usize>>()]; // k = 0: intervalli lunghi 1
        let mut k = 1;
        while (1 << k) <= n {
            let prec = &t[k - 1];
            let meta = 1 << (k - 1);
            // l'intervallo lungo 2^k che inizia in i = due metà lunghe 2^(k-1)
            let riga: Vec<usize> = (0..=n - (1 << k)).map(|i| migliore(a, prec[i], prec[i + meta])).collect();
            t.push(riga);
            k += 1;
        }
        SparseTable { a: a.to_vec(), t }
    }
    pub fn rmq(&self, i: usize, j: usize) -> usize {
        let len = j - i + 1;
        let k = (usize::BITS - 1 - len.leading_zeros()) as usize; // floor(log2 len): bit più significativo
        // due intervalli lunghi 2^k (si sovrappongono: per il minimo va bene)
        migliore(&self.a, self.t[k][i], self.t[k][j + 1 - (1 << k)]) // j + 1 - 2^k: niente underflow
    }
}
// fine:sparse

// inizio:blocchi
/// Soluzione #3: blocchi di b ~ log n, sparse table sui minimi dei blocchi. Spazio Theta(n), query Theta(log n).
pub struct RmqBlocchi {
    a: Vec<i64>,
    b: usize,
    pos_min: Vec<usize>, // pos_min[q] = posizione (in a) del minimo del blocco q
    st: SparseTable,     // sui minimi dei blocchi: A' lungo n / b
}
impl RmqBlocchi {
    pub fn new(a: &[i64]) -> Self {
        let n = a.len();
        let b = (usize::BITS - n.leading_zeros()).max(1) as usize; // circa log2 n
        let pos_min: Vec<usize> = (0..n.div_ceil(b))
            .map(|q| (q * b..((q + 1) * b).min(n)).fold(q * b, |m, p| migliore(a, m, p)))
            .collect();
        let minimi: Vec<i64> = pos_min.iter().map(|&p| a[p]).collect();
        RmqBlocchi { a: a.to_vec(), b, st: SparseTable::new(&minimi), pos_min }
    }
    fn scansione(&self, i: usize, j: usize) -> usize {
        (i..=j).fold(i, |m, p| migliore(&self.a, m, p))
    }
    pub fn rmq(&self, i: usize, j: usize) -> usize {
        let (bi, bj) = (i / self.b, j / self.b);
        if bj <= bi + 1 {
            return self.scansione(i, j); // stesso blocco o blocchi vicini: al più 2b elementi
        }
        let sx = self.scansione(i, (bi + 1) * self.b - 1); // suffisso del primo blocco
        let mezzo = self.pos_min[self.st.rmq(bi + 1, bj - 1)]; // blocchi interi: O(1)
        let dx = self.scansione(bj * self.b, j); // prefisso dell'ultimo blocco
        migliore(&self.a, migliore(&self.a, sx, mezzo), dx)
    }
}
// fine:blocchi

// inizio:cartesiano
/// Albero cartesiano con uno stack, Theta(n). padre[i] = padre del nodo i (None per la radice).
/// Radice = minimo più a sinistra; a sinistra l'albero del pezzo a sinistra, idem a destra.
pub fn albero_cartesiano(a: &[i64]) -> Vec<Option<usize>> {
    let n = a.len();
    let mut padre = vec![None; n];
    let mut stack: Vec<usize> = Vec::new(); // il "bordo destro" dell'albero costruito finora
    for i in 0..n {
        let mut ultimo = None;
        while let Some(&t) = stack.last() {
            if a[t] > a[i] {
                // STRETTAMENTE maggiore: con i pareggi vince quello a sinistra
                ultimo = stack.pop();
            } else {
                break;
            }
        }
        if let Some(u) = ultimo {
            padre[u] = Some(i); // ciò che ho tolto diventa il sottoalbero sinistro di i
        }
        if let Some(&t) = stack.last() {
            padre[i] = Some(t); // i è il figlio destro della cima dello stack
        }
        stack.push(i);
    }
    padre
}

/// LCA "ingenuo" risalendo i padri (basta per verificare che RMQ(i, j) = LCA(i, j))
pub fn lca(padre: &[Option<usize>], i: usize, j: usize) -> usize {
    let antenati = |mut x: usize| {
        let mut v = vec![x];
        while let Some(p) = padre[x] { v.push(p); x = p; }
        v
    };
    let ai = antenati(i);
    *antenati(j).iter().find(|x| ai.contains(x)).unwrap()
}
// fine:cartesiano

// inizio:louds
/// LOUDS di un albero ordinato dato con le liste dei figli (radice = 0): grado in unario,
/// livello per livello. Grado d -> d zeri e un 1. Totale 2n - 1 bit.
pub fn louds(figli: &[Vec<usize>]) -> String {
    let mut out = String::new();
    let mut coda = std::collections::VecDeque::from([0usize]);
    while let Some(u) = coda.pop_front() {
        for &c in &figli[u] {
            out.push('0');
            coda.push_back(c);
        }
        out.push('1');
    }
    out
}

/// BP: "(" entrando in un nodo, ")" uscendo. 2n bit.
pub fn bp(figli: &[Vec<usize>], u: usize, out: &mut String) {
    out.push('(');
    for &c in &figli[u] {
        bp(figli, c, out);
    }
    out.push(')');
}
// fine:louds

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    fn brute(a: &[i64], i: usize, j: usize) -> usize {
        (i..=j).fold(i, |m, p| migliore(a, m, p))
    }
    #[test]
    fn esempi() {
        let a = [5, 2, 7, 3, 8, 1, 6, 4];
        let s = SparseTable::new(&a);
        assert_eq!(s.rmq(0, 6), 5);
        assert_eq!(s.rmq(2, 6), 5);
        let p = albero_cartesiano(&[2, 1, 1, 3, 2, 2, 1, 2]);
        assert_eq!(p, vec![Some(1), None, Some(1), Some(4), Some(6), Some(4), Some(2), Some(6)]);
        assert_eq!(lca(&p, 3, 7), 6);
        // albero della lavagna (L17): radice con 2 figli, ognuno con 1 figlio... (001 001 01 01 1 1 1)
        let figli = vec![vec![1, 2], vec![3, 4], vec![5], vec![6], vec![], vec![], vec![]];
        assert_eq!(louds(&figli), "0010010101111");
        let mut s = String::new();
        bp(&figli, 0, &mut s);
        assert_eq!(s.len(), 14);
    }
    #[test]
    fn random() {
        let mut g = Rng(41);
        for _ in 0..300 {
            let n = 1 + g.below(40) as usize;
            let a: Vec<i64> = (0..n).map(|_| g.below(6) as i64).collect();
            let full = tabella_completa(&a);
            let s = SparseTable::new(&a);
            let b = RmqBlocchi::new(&a);
            let p = albero_cartesiano(&a);
            for i in 0..n {
                for j in i..n {
                    let e = brute(&a, i, j);
                    assert_eq!(full[i][j], e);
                    assert_eq!(s.rmq(i, j), e);
                    assert_eq!(b.rmq(i, j), e);
                    assert_eq!(lca(&p, i, j), e);
                }
            }
        }
    }
}
