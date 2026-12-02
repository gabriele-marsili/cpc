//! Codice del prof, VERBATIM dalle sue note 2026 "Range Minimum Queries"
//! (https://pages.di.unipi.it/rossano/blog/2026/rmq/, lette il 02/12/2026), sezioni
//! "Solution #2: the sparse table", "RMQ as a Building Block: Colored Range Queries" e
//! "The Cartesian Tree as a Lens: Jumps between Inversions".
//! Solo commenti aggiunti (righe che iniziano con `// [claude]`); i test sono miei
//! e controllano TUTTI i numeri degli esempi della pagina.

// ---------------------------------------------------------------------------
// Solution #2: the sparse table (codice del prof, già in l17::prof_blog)
// ---------------------------------------------------------------------------

pub struct SparseTable<'a> {
    a: &'a [i64],
    table: Vec<Vec<usize>>, // table[i][k] = rmq(i, i + 2^k - 1)
}

impl<'a> SparseTable<'a> {
    // The position of the smaller value, the left one on ties.
    fn min_pos(&self, x: usize, y: usize) -> usize {
        if self.a[x] <= self.a[y] { x } else { y }
    }

    pub fn new(a: &'a [i64]) -> Self {
        let n = a.len();
        let mut st = SparseTable { a, table: (0..n).map(|i| vec![i]).collect() };
        let mut k = 1;
        while (1 << k) <= n {
            let half = 1 << (k - 1);
            for i in 0..=n - (1 << k) {
                let m = st.min_pos(st.table[i][k - 1], st.table[i + half][k - 1]);
                st.table[i].push(m);
            }
            k += 1;
        }
        st
    }

    // Position of the minimum in a[i..=j], the leftmost one on ties; requires i <= j.
    pub fn rmq(&self, i: usize, j: usize) -> usize {
        let len = j - i + 1;
        let k = (usize::BITS - 1 - len.leading_zeros()) as usize; // floor(log2(len))
        // [claude] `j + 1 - (1 << k)` e non `j - (1 << k) + 1`: niente underflow su usize
        self.min_pos(self.table[i][k], self.table[j + 1 - (1 << k)][k])
    }
}

// ---------------------------------------------------------------------------
// Colored range queries (codice del prof)
// ---------------------------------------------------------------------------

use std::collections::HashMap;

// prev[x] = previous position with the same color as a[x], or -1.
pub fn previous_occurrences(a: &[i64]) -> Vec<i64> {
    let mut last = HashMap::new();
    a.iter()
        .enumerate()
        .map(|(x, &c)| last.insert(c, x as i64).unwrap_or(-1))
        .collect()
}

// The distinct colors of a[i..=j]; st is a sparse table on prev.
pub fn distinct(a: &[i64], prev: &[i64], st: &SparseTable, i: usize, j: usize) -> Vec<i64> {
    let mut colors = Vec::new();
    report(a, prev, st, i as i64, i as i64, j as i64, &mut colors);
    colors
}

fn report(a: &[i64], prev: &[i64], st: &SparseTable, i: i64, l: i64, r: i64, out: &mut Vec<i64>) {
    if l > r {
        return;
    }
    let m = st.rmq(l as usize, r as usize);
    if prev[m] >= i {
        return; // no first occurrence in [l, r]
    }
    out.push(a[m]); // m is the first occurrence of its color in [i, j]
    report(a, prev, st, i, l, m as i64 - 1, out);
    report(a, prev, st, i, m as i64 + 1, r, out);
}

// ---------------------------------------------------------------------------
// Maxima reachable through inversions (Codeforces 2031D) (codice del prof)
// ---------------------------------------------------------------------------

pub fn group_max(a: &[u64]) -> Vec<u64> {
    let n = a.len();
    let mut pmax = a.to_vec(); // pmax[i] = max of a[0..=i]
    for i in 1..n {
        pmax[i] = pmax[i].max(pmax[i - 1]);
    }
    let mut ans = vec![0; n];
    ans[n - 1] = pmax[n - 1];
    let mut smin = a[n - 1]; // min of a[i+1..]
    for i in (0..n - 1).rev() {
        ans[i] = if pmax[i] > smin { ans[i + 1] } else { pmax[i] };
        smin = smin.min(a[i]);
    }
    ans
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    // Esempio della pagina (e della lavagna di L17-L18)
    const C: [i64; 8] = [2, 1, 1, 2, 2, 2, 1, 3];

    #[test]
    fn colors_numbers_of_the_page() {
        let prev = previous_occurrences(&C);
        assert_eq!(prev, vec![-1, -1, 1, 0, 3, 4, 2, -1]);
        let st = SparseTable::new(&prev);
        let d = distinct(&C, &prev, &st, 3, 6);
        assert_eq!(d.iter().copied().collect::<BTreeSet<_>>(), BTreeSet::from([1, 2]));
        // "these positions are 3, with P[3] = 0, and 6, with P[6] = 2"
        let firsts: Vec<usize> = (3..=6).filter(|&p| prev[p] < 3).collect();
        assert_eq!(firsts, vec![3, 6]);
        // l'ordine in cui li riporta la ricorsione: prima il minimo di P[3..6] (posizione 3, P = 0), poi 6
        assert_eq!(d, vec![2, 1]);
    }

    #[test]
    fn whole_array_from_the_board_l_0() {
        // a lezione (35:00): "this is the whole range", l = 0: i valori di P < 0 sono le posizioni 0, 1, 7
        let prev = previous_occurrences(&C);
        let st = SparseTable::new(&prev);
        let mut d = distinct(&C, &prev, &st, 0, 7);
        d.sort();
        assert_eq!(d, vec![1, 2, 3]);
    }

    #[test]
    fn distinct_vs_brute_and_each_color_once() {
        let mut s = 777u64;
        for n in 1..50 {
            let a: Vec<i64> = (0..n).map(|_| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s % 6) as i64 }).collect();
            let prev = previous_occurrences(&a);
            let st = SparseTable::new(&prev);
            for i in 0..n {
                for j in i..n {
                    let d = distinct(&a, &prev, &st, i, j);
                    let set: BTreeSet<i64> = d.iter().copied().collect();
                    assert_eq!(set.len(), d.len(), "un colore riportato due volte");
                    assert_eq!(set, a[i..=j].iter().copied().collect::<BTreeSet<_>>());
                }
            }
        }
    }

    // Esempio della pagina e della lavagna (L18, 67:38)
    const J: [u64; 9] = [3, 5, 1, 8, 2, 10, 9, 12, 11];

    #[test]
    fn jumps_numbers_of_the_page() {
        // tre gruppi: posizioni 0..=4 (max 8), 5..=6 (max 10), 7..=8 (max 12)
        assert_eq!(group_max(&J), vec![8, 8, 8, 8, 8, 10, 10, 12, 12]);
        // "all the seven inversions"
        let inv = (0..9).flat_map(|p| (p + 1..9).map(move |q| (p, q))).filter(|&(p, q)| J[p] > J[q]).count();
        assert_eq!(inv, 7);
        // tagli: dopo la posizione 4 (8 <= 9) e dopo la 6 (10 <= 11)
        let cuts: Vec<usize> = (0..8)
            .filter(|&i| J[..=i].iter().max() <= J[i + 1..].iter().min())
            .collect();
        assert_eq!(cuts, vec![4, 6]);
    }

    #[test]
    fn group_max_vs_brute() {
        let mut s = 99u64;
        for n in 1..40 {
            for _ in 0..20 {
                let a: Vec<u64> = (0..n).map(|_| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s % 10 }).collect();
                assert_eq!(group_max(&a), crate::jumps::brute(&a), "a={a:?}");
            }
        }
    }
}
