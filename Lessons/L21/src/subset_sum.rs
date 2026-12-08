//! [claude] Subset sum: c'è un sottoinsieme di S (interi positivi) con somma V?
//! "Stessa tabella del knapsack, booleani": M(i, v') = M(i-1, v') OR M(i-1, v' - s_i) (se v' >= s_i),
//! M(0, 0) = true, M(0, v' > 0) = false. Θ(nV).
//! Domande extra della slide: quanti sottoinsiemi (stessa tabella con + al posto di OR) e tutti i sottoinsiemi.

pub fn table(s: &[usize], target: usize) -> Vec<Vec<bool>> {
    let mut m = vec![vec![false; target + 1]; s.len() + 1];
    m[0][0] = true;
    for i in 1..=s.len() {
        for v in 0..=target {
            m[i][v] = m[i - 1][v] || (v >= s[i - 1] && m[i - 1][v - s[i - 1]]);
        }
    }
    m
}

pub fn exists(s: &[usize], target: usize) -> bool {
    table(s, target)[s.len()][target]
}

pub fn count(s: &[usize], target: usize) -> u64 {
    let mut c = vec![0u64; target + 1];
    c[0] = 1;
    for &x in s {
        for v in (x..=target).rev() {
            c[v] += c[v - x];
        }
    }
    c[target]
}

/// Tutti i sottoinsiemi con somma V, percorrendo la tabella all'indietro (rami solo dove M è true).
pub fn all(s: &[usize], target: usize) -> Vec<Vec<usize>> {
    let m = table(s, target);
    let mut out = Vec::new();
    fn go(s: &[usize], m: &[Vec<bool>], i: usize, v: usize, cur: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if i == 0 {
            if v == 0 {
                let mut x = cur.clone();
                x.reverse();
                out.push(x);
            }
            return;
        }
        if m[i - 1][v] {
            go(s, m, i - 1, v, cur, out);
        }
        if v >= s[i - 1] && m[i - 1][v - s[i - 1]] {
            cur.push(s[i - 1]);
            go(s, m, i - 1, v - s[i - 1], cur, out);
            cur.pop();
        }
    }
    if m[s.len()][target] {
        go(s, &m, s.len(), target, &mut Vec::new(), &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slide_example() {
        let s = [3, 2, 5, 1];
        assert!(exists(&s, 6));
        assert_eq!(count(&s, 6), 2);
        let mut a = all(&s, 6);
        a.sort();
        assert_eq!(a, vec![vec![3, 2, 1], vec![5, 1]]);
        let t = table(&s, 6);
        // riga del 3: solo 0 e 3; riga del 2: 0 2 3 5
        assert_eq!(t[1], vec![true, false, false, true, false, false, false]);
        assert_eq!(t[2], vec![true, false, true, true, false, true, false]);
        assert!(!exists(&s, 12) && exists(&s, 11));
    }

    #[test]
    fn random_vs_brute() {
        let mut r = 9u64;
        for n in 0..12 {
            let s: Vec<usize> = (0..n).map(|_| { r ^= r << 13; r ^= r >> 7; r ^= r << 17; 1 + (r % 9) as usize }).collect();
            for v in 0..30 {
                let brute = (0u32..1 << n).filter(|&m| (0..n).filter(|&i| m >> i & 1 == 1).map(|i| s[i]).sum::<usize>() == v).count() as u64;
                assert_eq!(count(&s, v), brute);
                assert_eq!(exists(&s, v), brute > 0);
                assert_eq!(all(&s, v).len() as u64, brute);
            }
        }
    }
}
