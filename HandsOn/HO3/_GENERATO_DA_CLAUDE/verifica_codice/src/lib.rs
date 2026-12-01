#![allow(dead_code)]
// Codice copiato VERBATIM dalle note del prof (30/11/2026)
use num::FromPrimitive;
use num::Num;
use std::cmp::PartialOrd;

fn binary_search_range<T, F>(low: T, high: T, pred: F) -> Option<T>
where
    T: Num + PartialOrd + FromPrimitive + Copy,
    F: Fn(T) -> bool,
{
    let mut low = low;
    let mut high = high;

    let mut ans = None;

    while low < high {
        let middle = low + (high - low) / FromPrimitive::from_u64(2).unwrap();

        match pred(middle) {
            true => {
                low = middle + T::one();
                ans = Some(middle)
            }
            false => high = middle,
        }
    }

    ans
}

fn sqrt(v: u64) -> u64 {
    binary_search_range(0, v.saturating_add(1), |x| x == 0 || x <= v / x).unwrap()
}

fn select_intervals(intervals: &mut Vec<(usize, usize)>, c: usize) -> Option<usize> {

    let l = intervals
        .iter()
        .fold(0, |acc, interval| acc + interval.1 - interval.0 + 1); // overall length

    if l < c {
        // there is no solution
        return None;
    }

    intervals.sort_unstable();

    let span = intervals[intervals.len() - 1].1 - intervals[0].0;

    // A closure implements our predicate
    let pred = |d: usize| -> bool {
        let mut last_selected = intervals[0].0;
        let mut cnt = 1;
        for &interval in intervals.iter() {
            while cnt < c && interval.0.max(last_selected + d) <= interval.1 {
                last_selected = interval.0.max(last_selected + d);
                cnt += 1;
            }
        }

        cnt >= c
    };

    binary_search_range(1, span + 1, pred)
}

fn binary_search<T: Ord>(arr: &[T], key: T) -> Option<usize> {
    let mut low = 0;
    let mut high = arr.len();

    while low < high {
        let middle = low + (high - low)/2;

        match key.cmp(&arr[middle]) {
            std::cmp::Ordering::Equal   => return Some(middle),
            std::cmp::Ordering::Less    => high = middle,
            std::cmp::Ordering::Greater => low = middle + 1,
        }
    }
    None
}

fn binary_search_first<T: Ord>(arr: &[T], key: T) -> Option<usize> {
    let mut low = 0;
    let mut high = arr.len(); // note that high is excluded

    let mut ans = None;

    while low < high {
        let middle = low + (high - low) / 2;

        match key.cmp(&arr[middle]) {
            std::cmp::Ordering::Equal => {
                ans = Some(middle);
                high = middle
            }
            std::cmp::Ordering::Less => high = middle,
            std::cmp::Ordering::Greater => low = middle + 1,
        }
    }

    ans
}

#[cfg(test)]
mod tests {
    use super::*;
    struct R(u64);
    impl R { fn b(&mut self, n: u64) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 % n } }
    fn feasible(iv: &[(usize, usize)], c: usize, d: usize) -> bool {
        let pts: Vec<usize> = iv.iter().flat_map(|&(a, b)| a..=b).collect();
        fn rec(p: &[usize], i: usize, c: usize, d: usize, last: Option<usize>, k: usize) -> bool {
            if k == c { return true; }
            if i == p.len() { return false; }
            if last.map_or(true, |l| p[i] >= l + d) && rec(p, i + 1, c, d, Some(p[i]), k + 1) { return true; }
            rec(p, i + 1, c, d, last, k)
        }
        let mut s = pts.clone(); s.sort();
        rec(&s, 0, c, d, None, 0)
    }
    #[test]
    fn tutto() {
        let mut r = R(12345);
        // binary_search e prima occorrenza
        for _ in 0..20000 {
            let n = r.b(12) as usize;
            let mut a: Vec<i64> = (0..n).map(|_| r.b(6) as i64).collect(); a.sort();
            let k = r.b(7) as i64;
            let f = binary_search(&a, k);
            match f { Some(i) => assert_eq!(a[i], k), None => assert!(!a.contains(&k)) }
            assert_eq!(binary_search_first(&a, k), a.iter().position(|&x| x == k));
        }
        // sqrt, anche sui casi estremi
        for v in (0..100000u64).chain([u64::MAX, u64::MAX - 1, (1u64 << 32) * (1u64 << 32 - 1)]) {
            let s = sqrt(v);
            assert!((s as u128) * (s as u128) <= v as u128 && ((s + 1) as u128) * ((s + 1) as u128) > v as u128, "v={v}");
        }
        // social distancing contro la forza bruta
        for _ in 0..3000 {
            let n = 1 + r.b(4) as usize;
            let mut iv = vec![]; let mut x = r.b(3) as usize;
            for _ in 0..n { let a = x; let b = a + r.b(4) as usize; iv.push((a, b)); x = b + 1 + r.b(5) as usize; }
            // ordine casuale in input
            for i in 0..iv.len() { let j = r.b(iv.len() as u64) as usize; iv.swap(i, j); }
            let c = 2 + r.b(4) as usize;
            let tot: usize = iv.iter().map(|&(a, b)| b - a + 1).sum();
            let exp = if tot < c { None } else { (1..=60).filter(|&d| feasible(&iv, c, d)).max() };
            assert_eq!(select_intervals(&mut iv.clone(), c), exp, "{iv:?} c={c}");
        }
    }
}
