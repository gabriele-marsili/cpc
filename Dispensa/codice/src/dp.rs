//! Cap. 21: programmazione dinamica, prima lezione (L19).

// inizio:fibmemo
/// Top-down: la ricorsione + una tabella. Ogni sottoproblema si calcola una volta: Theta(n).
pub fn fib_memo(n: usize, m: &mut Vec<Option<u64>>) -> u64 {
    if n <= 1 {
        return n as u64;
    }
    if m[n].is_none() {
        let v = fib_memo(n - 1, m) + fib_memo(n - 2, m);
        m[n] = Some(v);
    }
    m[n].unwrap()
}
// fine:fibmemo

// inizio:fibbu
/// Bottom-up: "le tonde diventano quadre", M[i] = M[i-1] + M[i-2]. Theta(n) tempo, Theta(n) spazio.
pub fn fib_bu(n: usize) -> u64 {
    let mut m = vec![0u64; n + 1];
    if n >= 1 {
        m[1] = 1;
    }
    for i in 2..=n {
        m[i] = m[i - 1] + m[i - 2];
    }
    m[n]
}

/// Servono solo gli ultimi due valori: O(1) spazio.
pub fn fib_due_variabili(n: usize) -> u64 {
    let (mut a, mut b) = (0u64, 1u64); // a = F(i), b = F(i+1)
    for _ in 0..n {
        (a, b) = (b, a.wrapping_add(b)); // b = F(n+1) può traboccare quando F(n) non trabocca
    }
    a
}
// fine:fibbu

// inizio:fibmat
type Mat = [[u64; 2]; 2];
fn per(x: &Mat, y: &Mat, m: u64) -> Mat {
    let mut z = [[0u64; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            let s = x[i][0] as u128 * y[0][j] as u128 + x[i][1] as u128 * y[1][j] as u128;
            z[i][j] = (s % m as u128) as u64;
        }
    }
    z
}
/// A = [[1,1],[1,0]], A^n = [[F(n+1),F(n)],[F(n),F(n-1)]]: F(n) mod m in O(log n) prodotti 2x2.
pub fn fib_matrice(n: u64, m: u64) -> u64 {
    let (mut ris, mut a, mut e) = ([[1 % m, 0], [0, 1 % m]], [[1 % m, 1 % m], [1 % m, 0]], n);
    while e > 0 {
        if e & 1 == 1 {
            ris = per(&ris, &a, m); // il bit è 1: questo quadrato serve
        }
        a = per(&a, &a, m); // A, A^2, A^4, A^8, ...
        e >>= 1;
    }
    ris[0][1]
}
// fine:fibmat

// inizio:conteggi
/// Stringhe di n bit senza due zeri consecutivi: finisce con 1 (prima: una valida lunga n-1)
/// o con 10 (prima: una valida lunga n-2). M(n) = M(n-1) + M(n-2), M(0) = 1, M(1) = 2.
pub fn senza_due_zeri(n: usize) -> u64 {
    let (mut a, mut b) = (1u64, 2u64);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}
/// Tassellazioni 2xn con domino 1x2: ultima colonna verticale (n-1) o due orizzontali (n-2).
/// W(n) = W(n-1) + W(n-2), W(0) = 1, W(1) = 1: stessa ricorrenza, casi base diversi.
pub fn tassellazioni(n: usize) -> u64 {
    let (mut a, mut b) = (1u64, 1u64);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}
// fine:conteggi

// inizio:rod
/// Rod cutting: R(0) = 0, R(i) = max_{1<=l<=i} R(i-l) + p[l]. Theta(n^2).
/// Restituisce il ricavo massimo e i pezzi, ricostruiti all'indietro seguendo le "frecce".
pub fn rod_cutting(p: &[u64], n: usize) -> (u64, Vec<usize>) {
    let mut r = vec![0u64; n + 1];
    let mut ultimo = vec![0usize; n + 1]; // ultimo[i] = lunghezza dell'ultimo pezzo nell'ottimo per i
    for i in 1..=n {
        for l in 1..=i {
            // ultimo[i] == 0: accetta sempre la prima lunghezza (con prezzi tutti 0 non si va in loop)
            if ultimo[i] == 0 || r[i - l] + p[l] > r[i] {
                r[i] = r[i - l] + p[l];
                ultimo[i] = l;
            }
        }
    }
    let (mut i, mut pezzi) = (n, Vec::new());
    while i > 0 {
        pezzi.push(ultimo[i]);
        i -= ultimo[i];
    }
    (r[n], pezzi)
}
// fine:rod

// inizio:dag
/// Cammino minimo da 0 in un DAG con i nodi già in ordine topologico (archi u -> v con v > u):
/// si visitano i nodi da sinistra a destra rilassando gli archi uscenti. Niente heap: Theta(|V|+|E|).
/// Per il cammino MASSIMO: parti da -inf e usa max al posto di min.
pub fn cammino_minimo_dag(adj: &[Vec<(usize, i64)>]) -> Vec<Option<i64>> {
    let mut d: Vec<Option<i64>> = vec![None; adj.len()]; // None = +inf (non ancora raggiunto)
    if !d.is_empty() {
        d[0] = Some(0);
    }
    for u in 0..adj.len() {
        let Some(du) = d[u] else { continue };
        for &(v, c) in &adj[u] {
            if d[v].is_none_or(|dv| du + c < dv) {
                d[v] = Some(du + c); // rilassamento
            }
        }
    }
    d
}
// fine:dag

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn esempi_della_lavagna() {
        let f = [0u64, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55];
        for n in 0..=10 {
            assert_eq!(fib_memo(n, &mut vec![None; n + 1]), f[n]);
            assert_eq!(fib_bu(n), f[n]);
            assert_eq!(fib_due_variabili(n), f[n]);
            assert_eq!(fib_matrice(n as u64, 1_000_000_007), f[n]);
        }
        assert_eq!(fib_matrice(93, u64::MAX), fib_due_variabili(93));
        assert_eq!(senza_due_zeri(3), 5);
        assert_eq!((tassellazioni(1), tassellazioni(2), tassellazioni(3)), (1, 2, 3));
        let p = [0, 1, 5, 8, 9, 10, 17, 17, 20];
        let r: Vec<u64> = (0..=8).map(|n| rod_cutting(&p, n).0).collect();
        assert_eq!(r, vec![0, 1, 5, 8, 10, 13, 17, 18, 22]);
        let g = vec![
            vec![(1, 5), (2, 3)],
            vec![(2, 2), (3, 6)],
            vec![(3, 7), (4, 4), (5, 2)],
            vec![(4, -1), (5, 1)],
            vec![(5, -2)],
            vec![],
        ];
        let d: Vec<i64> = cammino_minimo_dag(&g).into_iter().map(Option::unwrap).collect();
        assert_eq!(d, vec![0, 5, 3, 10, 7, 5]);
    }

    #[test]
    fn casuali() {
        let mut r = Rng(2121);
        for n in 1..16usize {
            let brute = (0u64..1 << n).filter(|&s| (0..n - 1).all(|i| (s >> i) & 3 != 0)).count() as u64;
            assert_eq!(senza_due_zeri(n), brute);
            assert_eq!(tassellazioni(n), fib_due_variabili(n + 1));
            let p: Vec<u64> = (0..=n).map(|l| if l == 0 { 0 } else { r.below(20) }).collect();
            // forza bruta: tutte le composizioni di n
            let mut best = 0;
            for mask in 0u64..1 << (n - 1) {
                let (mut ult, mut tot) = (0, 0);
                for pos in 1..=n {
                    if pos == n || mask >> (pos - 1) & 1 == 1 {
                        tot += p[pos - ult];
                        ult = pos;
                    }
                }
                best = best.max(tot);
            }
            let (v, pezzi) = rod_cutting(&p, n);
            assert_eq!(v, best);
            assert_eq!(pezzi.iter().sum::<usize>(), n);
            assert_eq!(pezzi.iter().map(|&l| p[l]).sum::<u64>(), best);
        }
        assert_eq!(rod_cutting(&[0, 0, 0], 2), (0, vec![1, 1]));
    }
}
