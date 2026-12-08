//! [claude] Minimum Cost Path (slide L20): da in alto a sinistra a in basso a destra, solo giù o destra.
//! Come DAG (lezione): un nodo per cella, archi verso destra e verso il basso, peso = costo della cella
//! di arrivo, sorgente finta collegata alla prima cella. Come ricorrenza:
//! M(0,0) = A[0][0]; M(i,j) = A[i][j] + min(M(i-1,j), M(i,j-1)) (le celle fuori dalla matrice non contano).
//! Θ(nm) tempo; la tabella si riempie per righe.

pub fn table(a: &[Vec<i64>]) -> Vec<Vec<i64>> {
    let (n, m) = (a.len(), a[0].len());
    let mut t = vec![vec![0i64; m]; n];
    for i in 0..n {
        for j in 0..m {
            let best = match (i, j) {
                (0, 0) => 0,
                (0, _) => t[0][j - 1],
                (_, 0) => t[i - 1][0],
                _ => t[i - 1][j].min(t[i][j - 1]),
            };
            t[i][j] = a[i][j] + best;
        }
    }
    t
}

/// Le celle del cammino ottimo, dall'ultima all'indietro e poi rovesciate.
pub fn path(a: &[Vec<i64>]) -> Vec<(usize, usize)> {
    let t = table(a);
    let (mut i, mut j) = (a.len() - 1, a[0].len() - 1);
    let mut out = vec![(i, j)];
    while (i, j) != (0, 0) {
        if i == 0 || (j > 0 && t[i][j - 1] <= t[i - 1][j]) {
            j -= 1;
        } else {
            i -= 1;
        }
        out.push((i, j));
    }
    out.reverse();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slide_example() {
        let a = vec![vec![1, 2, 6, 9], vec![0, 0, 3, 1], vec![1, 7, 7, 2]];
        let t = table(&a);
        assert_eq!(t, vec![vec![1, 3, 9, 18], vec![1, 1, 4, 5], vec![2, 8, 11, 7]]);
        let p = path(&a);
        assert_eq!(p, vec![(0, 0), (1, 0), (1, 1), (1, 2), (1, 3), (2, 3)]);
        assert_eq!(p.iter().map(|&(i, j)| a[i][j]).sum::<i64>(), 7);
    }

    #[test]
    fn random_vs_all_paths() {
        fn brute(a: &[Vec<i64>], i: usize, j: usize) -> i64 {
            let (n, m) = (a.len(), a[0].len());
            if (i, j) == (n - 1, m - 1) {
                return a[i][j];
            }
            let mut best = i64::MAX;
            if i + 1 < n { best = best.min(brute(a, i + 1, j)); }
            if j + 1 < m { best = best.min(brute(a, i, j + 1)); }
            a[i][j] + best
        }
        let mut s = 5u64;
        for n in 1..6 {
            for m in 1..6 {
                let a: Vec<Vec<i64>> = (0..n).map(|_| (0..m).map(|_| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s % 19) as i64 - 4 }).collect()).collect();
                assert_eq!(table(&a)[n - 1][m - 1], brute(&a, 0, 0));
                assert_eq!(path(&a).iter().map(|&(i, j)| a[i][j]).sum::<i64>(), brute(&a, 0, 0));
            }
        }
    }
}
