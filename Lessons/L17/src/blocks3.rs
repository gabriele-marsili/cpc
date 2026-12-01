//! [claude] Solution #3 (blocchi di log n + sparse table del prof sui minimi dei blocchi),
//! per l'esperimento suggerito dal prof a lezione (14:13): "which one is faster?".

use crate::prof_blog::SparseTable;

pub struct Blocks3<'a> {
    a: &'a [i64],
    b: usize,
    pos: Vec<usize>,   // A': posizione del minimo di ogni blocco
    vals: Vec<i64>,    // valori in A' (servono alla sparse table del prof, che lavora su &[i64])
}

impl<'a> Blocks3<'a> {
    pub fn new(a: &'a [i64]) -> Self {
        let n = a.len().max(2);
        let b = (usize::BITS - n.leading_zeros()) as usize; // ~ log n
        let pos: Vec<usize> = (0..a.len().div_ceil(b))
            .map(|t| {
                let (lo, hi) = (t * b, ((t + 1) * b).min(a.len()));
                (lo..hi).fold(lo, |m, x| if a[x] < a[m] { x } else { m })
            })
            .collect();
        let vals = pos.iter().map(|&p| a[p]).collect();
        Blocks3 { a, b, pos, vals }
    }

    pub fn vals(&self) -> &[i64] { &self.vals }

    fn scan(&self, lo: usize, hi: usize) -> usize {
        (lo..=hi).fold(lo, |m, x| if self.a[x] < self.a[m] { x } else { m })
    }

    /// `st` = sparse table del prof costruita su `self.vals()`.
    pub fn rmq(&self, st: &SparseTable, i: usize, j: usize) -> usize {
        let (ti, tj) = (i / self.b, j / self.b);
        if tj <= ti + 1 {
            return self.scan(i, j);
        }
        let better = |x: usize, y: usize| if self.a[x] <= self.a[y] { x } else { y };
        let left = self.scan(i, (ti + 1) * self.b - 1);
        let mid = self.pos[st.rmq(ti + 1, tj - 1)];
        let right = self.scan(tj * self.b, j);
        better(better(left, mid), right)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vs_brute() {
        let mut s = 8u64;
        for n in 1..120 {
            let a: Vec<i64> = (0..n).map(|_| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s % 9) as i64 }).collect();
            let q = Blocks3::new(&a);
            let st = SparseTable::new(q.vals());
            for i in 0..n { for j in i..n {
                let want = (i..=j).fold(i, |m, x| if a[x] < a[m] { x } else { m });
                assert_eq!(q.rmq(&st, i, j), want);
            }}
        }
    }
}
