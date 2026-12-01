// Codeforces 1201C - Maximum Median. Written by Claude (AI), reviewed by Gabriele Marsili.
// Binary search the answer on the median x.
// Predicate: "can the median become at least x with at most k operations?"
//   After sorting, it is enough to raise to at least x the elements from a[n/2] on
//   (the ones before do not affect the median): this needs sum(max(0, x - a[i])) operations.
// Monotone: a larger x never costs fewer operations -> T..T F..F, we look for the last T.
// Range: [a[n/2], a[n/2] + k] (each operation raises the median by at most 1).
// Cost: O(n log n) for sorting + O(n log k) for the search.
use std::io::{self, Read};

fn feasible(a: &[i64], x: i64, k: i64) -> bool {
    let mut ops: i64 = 0;
    for &v in &a[a.len() / 2..] {
        if v < x {
            ops += x - v;
            if ops > k {
                return false; // early exit: no need to keep summing
            }
        }
    }
    true
}

fn max_median(mut a: Vec<i64>, k: i64) -> i64 {
    a.sort_unstable();
    let mid = a[a.len() / 2];
    // last true in [lo, hi): lo is always true (x = current median, 0 operations)
    let (mut lo, mut hi) = (mid, mid + k + 1);
    while hi - lo > 1 {
        let x = lo + (hi - lo) / 2;
        if feasible(&a, x, k) {
            lo = x; // x is feasible: the answer is at least x
        } else {
            hi = x; // x is too large: the answer is below x
        }
    }
    lo
}

fn main() {
    let mut s = String::new();
    io::stdin().read_to_string(&mut s).unwrap();
    let mut it = s.split_ascii_whitespace().map(|t| t.parse::<i64>().unwrap());
    let n = it.next().unwrap() as usize;
    let k = it.next().unwrap();
    let a: Vec<i64> = (0..n).map(|_| it.next().unwrap()).collect();
    println!("{}", max_median(a, k));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn official_examples() {
        assert_eq!(max_median(vec![1, 3, 5], 2), 5);
        assert_eq!(max_median(vec![1, 2, 1, 1, 1], 5), 3);
        assert_eq!(max_median(vec![4, 1, 2, 4, 3, 4, 4], 7), 5);
    }
    #[test]
    fn brute_force() {
        let mut seed = 7u64;
        let mut r = |n: u64| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed % n };
        for _ in 0..2000 {
            let n = [1, 3, 5][r(3) as usize];
            let a: Vec<i64> = (0..n).map(|_| 1 + r(6) as i64).collect();
            let k = r(6) as i64;
            // brute force: try every target value x
            let mut b = a.clone(); b.sort();
            let best = (1..=20).filter(|&x| b[n / 2..].iter().map(|&v| (x - v).max(0)).sum::<i64>() <= k).max().unwrap();
            assert_eq!(max_median(a, k), best);
        }
        // large case: no overflow
        assert_eq!(max_median(vec![1_000_000_000; 199_999], 1_000_000_000), 1_000_000_000 + 10_000);
    }
}
