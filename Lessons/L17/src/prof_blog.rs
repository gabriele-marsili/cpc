//! Codice del prof, VERBATIM dalle sue note 2026 "Range Minimum Queries"
//! (https://pages.di.unipi.it/rossano/blog/2026/rmq/, lette il 24/11/2026).
//! Solo commenti aggiunti (righe che iniziano con `// [claude]`); i test sono miei
//! e controllano TUTTI i numeri degli esempi della pagina.

// ---------------------------------------------------------------------------
// Solution #2: the sparse table (codice del prof)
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

    // [claude] accesso in sola lettura alla tabella, solo per i test sui numeri della pagina
    pub fn entry(&self, i: usize, k: usize) -> Option<usize> {
        self.table.get(i).and_then(|r| r.get(k)).copied()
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    const A: [i64; 8] = [5, 2, 7, 3, 8, 1, 6, 4];

    fn brute(a: &[i64], i: usize, j: usize) -> usize {
        (i..=j).fold(i, |b, x| if a[x] < a[b] { x } else { b })
    }

    #[test]
    fn running_example_rmq_2_6_is_5() {
        let st = SparseTable::new(&A);
        assert_eq!(st.rmq(2, 6), 5);
        assert_eq!(st.rmq(0, 6), 5);
    }

    #[test]
    fn sparse_table_numbers_of_the_page() {
        let st = SparseTable::new(&A);
        // 21 entries in total: 8 + 7 + 5 + 1
        let count: usize = (0..8).map(|i| (0..4).filter(|&k| st.entry(i, k).is_some()).count()).sum();
        assert_eq!(count, 21);
        assert_eq!(st.entry(2, 1), Some(3)); // [2,3]
        assert_eq!(st.entry(4, 1), Some(5)); // [4,5]
        assert_eq!(st.entry(2, 2), Some(5)); // [2,5]
        assert_eq!(st.entry(3, 2), Some(5)); // [3,6]
        assert_eq!(st.entry(0, 2), Some(1)); // [0,3]
    }

    #[test]
    fn full_table_row_2_of_the_page() {
        // M[2][2..=7] = 2, 3, 3, 5, 5, 5
        let row: Vec<usize> = (2..8).map(|j| brute(&A, 2, j)).collect();
        assert_eq!(row, vec![2, 3, 3, 5, 5, 5]);
        assert_eq!(8 * 9 / 2, 36);
    }

    #[test]
    fn blocks_example_of_the_page() {
        // b = 3, blocchi [5,2,7] [3,8,1] [6,4], A' = [1,5,7]
        let b = 3;
        let ap: Vec<usize> = A.chunks(b).enumerate().map(|(t, c)| t * b + brute(c, 0, c.len() - 1)).collect();
        assert_eq!(ap, vec![1, 5, 7]);
    }

    #[test]
    fn sparse_table_all_ranges_vs_brute() {
        let mut s = 12345u64;
        for n in 1..60 {
            let a: Vec<i64> = (0..n).map(|_| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s % 7) as i64 }).collect();
            let st = SparseTable::new(&a);
            for i in 0..n {
                for j in i..n {
                    assert_eq!(st.rmq(i, j), brute(&a, i, j), "a={a:?} i={i} j={j}");
                }
            }
        }
    }

    const C: [i64; 8] = [2, 1, 1, 2, 2, 2, 1, 3];

    #[test]
    fn colors_numbers_of_the_page() {
        let prev = previous_occurrences(&C);
        assert_eq!(prev, vec![-1, -1, 1, 0, 3, 4, 2, -1]);
        let st = SparseTable::new(&prev);
        let d = distinct(&C, &prev, &st, 3, 6);
        assert_eq!(d.iter().copied().collect::<BTreeSet<_>>(), BTreeSet::from([1, 2]));
        assert_eq!(d.len(), 2);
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
}
