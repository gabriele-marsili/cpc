//! [claude] Albero cartesiano (L17, 23/11/2026). Codice mio, non del prof.
//!
//! Radice = posizione del minimo (il più a sinistra in caso di pareggio); sottoalbero sinistro =
//! albero cartesiano della parte a sinistra, destro = della parte a destra.
//! RMQ(i, j) = LCA(i, j).

/// Costruzione ricorsiva, come definita a lezione: Θ(n²) nel caso peggiore (array ordinato).
/// Restituisce (radice, left, right) con i nodi = posizioni dell'array.
pub fn build_recursive(a: &[i64]) -> (Option<usize>, Vec<Option<usize>>, Vec<Option<usize>>) {
    fn go(a: &[i64], lo: usize, hi: usize, l: &mut [Option<usize>], r: &mut [Option<usize>]) -> Option<usize> {
        if lo >= hi {
            return None;
        }
        let m = (lo..hi).fold(lo, |b, x| if a[x] < a[b] { x } else { b });
        l[m] = go(a, lo, m, l, r);
        r[m] = go(a, m + 1, hi, l, r);
        Some(m)
    }
    let n = a.len();
    let (mut l, mut r) = (vec![None; n], vec![None; n]);
    let root = go(a, 0, n, &mut l, &mut r);
    (root, l, r)
}

/// [extra] Costruzione con uno stack in Θ(n): lo stack contiene il "ramo destro" dell'albero
/// dei primi x elementi. Per tenere il minimo PIÙ A SINISTRA alla radice, si toglie dallo stack
/// solo ciò che è strettamente maggiore.
pub fn build_stack(a: &[i64]) -> (Option<usize>, Vec<Option<usize>>, Vec<Option<usize>>) {
    let n = a.len();
    let (mut l, mut r) = (vec![None; n], vec![None; n]);
    let mut st: Vec<usize> = Vec::new();
    for x in 0..n {
        let mut last = None;
        while let Some(&t) = st.last() {
            if a[t] > a[x] {
                last = st.pop();
            } else {
                break;
            }
        }
        l[x] = last;
        if let Some(&t) = st.last() {
            r[t] = Some(x);
        }
        st.push(x);
    }
    (st.first().copied(), l, r)
}

/// LCA ingenuo (risalgo con i padri): solo per verificare RMQ = LCA.
pub fn lca(root: usize, l: &[Option<usize>], r: &[Option<usize>], i: usize, j: usize) -> usize {
    let n = l.len();
    let mut parent = vec![usize::MAX; n];
    for v in 0..n {
        if let Some(c) = l[v] { parent[c] = v; }
        if let Some(c) = r[v] { parent[c] = v; }
    }
    let mut anc = vec![false; n];
    let mut v = i;
    loop {
        anc[v] = true;
        if v == root { break; }
        v = parent[v];
    }
    let mut v = j;
    while !anc[v] {
        v = parent[v];
    }
    v
}

/// Codice della forma "con etichette" delle note del prof: ogni nodo scrive "(" (radice),
/// "(L" o "(R", poi i figli, poi ")". Restituito come stringa per i test.
pub fn labelled_code(root: Option<usize>, l: &[Option<usize>], r: &[Option<usize>]) -> String {
    fn go(v: usize, tag: &str, l: &[Option<usize>], r: &[Option<usize>], s: &mut String) {
        s.push('(');
        s.push_str(tag);
        if let Some(c) = l[v] { go(c, "L", l, r, s); }
        if let Some(c) = r[v] { go(c, "R", l, r, s); }
        s.push(')');
    }
    let mut s = String::new();
    if let Some(v) = root { go(v, "", l, r, &mut s); }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brute(a: &[i64], i: usize, j: usize) -> usize {
        (i..=j).fold(i, |b, x| if a[x] < a[b] { x } else { b })
    }

    /// Esempio della lavagna (82:00) e degli appunti di Octech.
    const B: [i64; 8] = [2, 1, 1, 3, 2, 2, 1, 2];

    #[test]
    fn board_example() {
        let (root, l, r) = build_recursive(&B);
        assert_eq!(root, Some(1)); // minimo più a sinistra
        assert_eq!((l[1], r[1]), (Some(0), Some(2)));
        assert_eq!((l[2], r[2]), (None, Some(6)));
        assert_eq!((l[6], r[6]), (Some(4), Some(7)));
        assert_eq!((l[4], r[4]), (Some(3), Some(5)));
        // RMQ(3, 7) della lavagna: minimo 1 in posizione 6 = LCA(3, 7)
        assert_eq!(brute(&B, 3, 7), 6);
        assert_eq!(lca(1, &l, &r, 3, 7), 6);
        assert_eq!(build_stack(&B), (root, l, r));
    }

    #[test]
    fn prof_notes_example() {
        // note del prof: l'albero cartesiano di [5,2,7,3,8,1,6,4] ha codice ((()(()()))(()))
        // e con etichette ((L(L)(R(L)(R)))(R(L)))
        let a = [5, 2, 7, 3, 8, 1, 6, 4];
        let (root, l, r) = build_stack(&a);
        let s = labelled_code(root, &l, &r);
        assert_eq!(s, "((L(L)(R(L)(R)))(R(L)))");
        assert_eq!(s.replace(['L', 'R'], ""), "((()(()()))(()))");
        assert_eq!(lca(root.unwrap(), &l, &r, 2, 6), 5);
        // [3,1,2] e [9,4,7] stessa forma; [2,1] e [1,2] differiscono solo nelle etichette
        let c = |v: &[i64]| { let (ro, l, r) = build_stack(v); labelled_code(ro, &l, &r) };
        assert_eq!(c(&[3, 1, 2]), "((L)(R))");
        assert_eq!(c(&[3, 1, 2]), c(&[9, 4, 7]));
        assert_eq!(c(&[2, 1]), "((L))");
        assert_eq!(c(&[1, 2]), "((R))");
    }

    #[test]
    fn rmq_is_lca_random() {
        let mut s = 4242u64;
        for n in 1..40 {
            let a: Vec<i64> = (0..n).map(|_| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s % 5) as i64 }).collect();
            let (root, l, r) = build_recursive(&a);
            assert_eq!(build_stack(&a), (root, l.clone(), r.clone()), "a={a:?}");
            for i in 0..n {
                for j in i..n {
                    assert_eq!(lca(root.unwrap(), &l, &r, i, j), brute(&a, i, j), "a={a:?} i={i} j={j}");
                }
            }
        }
    }
}
