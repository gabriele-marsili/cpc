//! [claude] Codice di L2 (lunedì 21/09/2026) — Sliding Window Maxima.
//! `src/lib.rs` è di Octech: qui c'è solo il codice generato (aggiunta in lib.rs solo `pub mod claude;`).
//!
//! - `prof`: codice del prof VERBATIM dalla sua nota https://pages.di.unipi.it/rossano/blog/2023/swm/
//!   (brute force, BST, heap). La soluzione lineare con la deque è di L3 (vedi Lessons/L3).
//! - `lecture`: le stesse soluzioni come scritte alla lavagna (pseudocodice -> Rust), con
//!   la *lazy delete* sul max-heap esattamente come descritta a lezione.

pub mod prof {
    //! Verbatim dal blog del prof (solo commenti `// [claude]` aggiunti).
    use std::collections::BTreeSet;
    use std::collections::BinaryHeap;

    pub fn brute_force(v: &Vec<i32>, k: usize) -> Vec<i32> {
        let n = v.len();

        if k > n {
            return Vec::<i32>::new();
        }

        let mut maxs = Vec::with_capacity(n - k + 1);
        for i in 0..(n - k + 1) {
            let current_slice = &v[i..i + k];
            let max_value = *current_slice.iter().max().unwrap();
            maxs.push(max_value);
        }

        maxs
    }

    // [claude] la versione "one-line" della nota; si chiamava anch'essa brute_force
    pub fn brute_force_windows(v: &Vec<i32>, k: usize) -> Vec<i32> {
        v.windows(k).map(|w| *w.iter().max().unwrap()).collect()
    }

    pub fn bst(nums: &Vec<i32>, k: usize) -> Vec<i32> {
        let n = nums.len();
        if k > n {
            return Vec::<i32>::new();
        }

        let mut maxs = Vec::with_capacity(n - k + 1);

        let mut set = BTreeSet::new();
        let mut max_sf = nums[0];

        for (i, &v) in nums.iter().enumerate() {
            set.insert((v, i));

            // keep track of the max so far to avoid a costly query to the set
            max_sf = max_sf.max(v);

            if i >= k {
                set.remove(&(nums[i - k], i - k));
                if max_sf == nums[i - k] {
                    max_sf = set.last().unwrap().0;
                }
            }
            if i >= k - 1 {
                maxs.push(max_sf);
            }
        }

        maxs
    }

    pub fn heap(nums: &Vec<i32>, k: usize) -> Vec<i32> {
        let n = nums.len();

        if k > n {
            return Vec::<i32>::new();
        }

        let mut heap: BinaryHeap<(i32, usize)> = BinaryHeap::new();

        for i in 0..k - 1 {
            heap.push((nums[i], i));
        }

        let mut maxs = Vec::with_capacity(n - k + 1);

        for i in k - 1..n {
            heap.push((nums[i], i));
            while let Some((_, idx)) = heap.peek() {
                if *idx < i - (k - 1) {
                    heap.pop();
                } else {
                    break;
                }
            }
            maxs.push(heap.peek().unwrap().0);
        }
        maxs
    }
}

pub mod lecture {
    //! Le soluzioni della lavagna, tradotte in Rust (indici da 0; la lavagna usa A[1, n]).
    use std::collections::{BTreeMap, BinaryHeap};

    /// "Trivial solution Θ(n·k)": per ogni finestra M = A[i], poi M = max(M, A[j]).
    pub fn trivial(a: &[i32], k: usize) -> Vec<i32> {
        if k == 0 || k > a.len() {
            return vec![];
        }
        let mut r = Vec::new();
        for i in 0..=a.len() - k {
            let mut m = a[i];
            for j in i..i + k {
                m = m.max(a[j]);
            }
            r.push(m);
        }
        r
    }

    /// "Lazy delete": coppie <valore, posizione> nel max-heap. A ogni iterazione:
    /// inserisci il nuovo elemento; finché il massimo corrente è fuori dalla finestra,
    /// extract_max; riporta il massimo. #inserimenti = n, #estrazioni <= n => Θ(n log n).
    /// Restituisce anche il numero di estrazioni (per il test sul conteggio).
    pub fn lazy_heap(a: &[i32], k: usize) -> (Vec<i32>, usize) {
        if k == 0 || k > a.len() {
            return (vec![], 0);
        }
        let mut h = BinaryHeap::new();
        let (mut r, mut extractions) = (Vec::new(), 0);
        for (i, &x) in a.iter().enumerate() {
            h.push((x, i)); // insert the new element
            if i + 1 < k {
                continue; // la prima finestra non è ancora completa
            }
            // while curr_max is not in the window: extract_max
            while let Some(&(_, p)) = h.peek() {
                if p + k <= i {
                    h.pop();
                    extractions += 1;
                } else {
                    break;
                }
            }
            r.push(h.peek().unwrap().0); // report curr_max
        }
        (r, extractions)
    }

    /// BST come multiset (predecessor problem): finestra in un albero bilanciato,
    /// insert / delete / max in Θ(log k) => Θ(n log k). Rust: BTreeMap valore -> molteplicità.
    pub fn bst_multiset(a: &[i32], k: usize) -> Vec<i32> {
        if k == 0 || k > a.len() {
            return vec![];
        }
        let mut s: BTreeMap<i32, usize> = BTreeMap::new();
        let mut r = Vec::new();
        for i in 0..a.len() {
            *s.entry(a[i]).or_insert(0) += 1;
            if i >= k {
                let c = s.get_mut(&a[i - k]).unwrap();
                *c -= 1;
                if *c == 0 {
                    s.remove(&a[i - k]);
                }
            }
            if i + 1 >= k {
                r.push(*s.last_key_value().unwrap().0);
            }
        }
        r
    }

    /// Predecessor(x) = max{ y in S | y <= x } (esempio della lavagna: S = {1, 3, 4, 8}, x = 5 -> 4).
    pub fn predecessor(s: &std::collections::BTreeSet<i32>, x: i32) -> Option<i32> {
        s.range(..=x).next_back().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::{lecture::*, prof};

    const A: [i32; 9] = [1, 2, 3, 1, 4, 5, 2, 3, 1];

    fn reference(a: &[i32], k: usize) -> Vec<i32> {
        if k == 0 || k > a.len() {
            return vec![];
        }
        (0..=a.len() - k).map(|i| *a[i..i + k].iter().max().unwrap()).collect()
    }

    fn rand_vec(s: &mut u64, n: usize, m: u64) -> Vec<i32> {
        (0..n).map(|_| { *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; (*s % m) as i32 - 3 }).collect()
    }

    #[test]
    fn board_example() {
        // lavagna: A = 1 2 3 1 4 5 2 3 1, k = 3 -> 3 3 4 5 5 5 3
        let want = vec![3, 3, 4, 5, 5, 5, 3];
        assert_eq!(trivial(&A, 3), want);
        assert_eq!(lazy_heap(&A, 3).0, want);
        assert_eq!(bst_multiset(&A, 3), want);
        assert_eq!(prof::brute_force(&A.to_vec(), 3), want);
        assert_eq!(prof::brute_force_windows(&A.to_vec(), 3), want);
        assert_eq!(prof::bst(&A.to_vec(), 3), want);
        assert_eq!(prof::heap(&A.to_vec(), 3), want);
    }

    #[test]
    fn octech_naive_sol_py_output() {
        // naive_sol.py di Octech su A, k=3: stessa risposta (controllato anche eseguendo il .py)
        assert_eq!(trivial(&A, 3), vec![3, 3, 4, 5, 5, 5, 3]);
    }

    #[test]
    fn predecessor_board_example() {
        let s = std::collections::BTreeSet::from([1, 3, 4, 8]);
        assert_eq!(predecessor(&s, 5), Some(4));
        assert_eq!(predecessor(&s, 0), None);
        assert_eq!(predecessor(&s, 8), Some(8));
    }

    #[test]
    fn all_versions_vs_reference_random() {
        let mut s = 2109u64;
        for n in 1..60 {
            for _ in 0..10 {
                let a = rand_vec(&mut s, n, 7);
                for k in 1..=n {
                    let want = reference(&a, k);
                    assert_eq!(trivial(&a, k), want);
                    let (got, ex) = lazy_heap(&a, k);
                    assert_eq!(got, want, "a={a:?} k={k}");
                    assert!(ex <= n, "#estrazioni <= #inserimenti = n");
                    assert_eq!(bst_multiset(&a, k), want);
                    let v = a.to_vec();
                    assert_eq!(prof::brute_force(&v, k), want);
                    assert_eq!(prof::brute_force_windows(&v, k), want);
                    assert_eq!(prof::bst(&v, k), want);
                    assert_eq!(prof::heap(&v, k), want);
                }
            }
        }
    }

    #[test]
    fn heap_size_can_grow_to_n() {
        // array crescente: il massimo è sempre l'ultimo inserito, nessuna estrazione,
        // l'heap arriva a contenere tutti gli n elementi -> Θ(n log n) e non Θ(n log k)
        let a: Vec<i32> = (0..1000).collect();
        let (r, ex) = lazy_heap(&a, 3);
        assert_eq!(ex, 0);
        assert_eq!(r, reference(&a, 3));
    }
}
