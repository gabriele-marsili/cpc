//! [claude] Longest Common Subsequence (L20, 62:00-94:10). Sottoproblemi: i PREFISSI.
//! LCS[i][j] = lunghezza della LCS di S1[1..=i] e S2[1..=j]:
//!   0                                  se i == 0 o j == 0
//!   1 + LCS[i-1][j-1]                  se S1[i] == S2[j]
//!   max(LCS[i][j-1], LCS[i-1][j])      altrimenti
//! Θ(nm) tempo e spazio; per la sola lunghezza bastano due righe.

pub fn table(s1: &[u8], s2: &[u8]) -> Vec<Vec<usize>> {
    let (n, m) = (s1.len(), s2.len());
    let mut t = vec![vec![0usize; m + 1]; n + 1];
    for i in 1..=n {
        for j in 1..=m {
            t[i][j] = if s1[i - 1] == s2[j - 1] { 1 + t[i - 1][j - 1] } else { t[i][j - 1].max(t[i - 1][j]) };
        }
    }
    t
}

/// Una LCS, ricostruita all'indietro dall'ultima casella ("le frecce" della lavagna).
/// A parità tra sopra e sinistra va su: con l'esempio della lavagna dà BCBA.
pub fn one_lcs(s1: &[u8], s2: &[u8]) -> Vec<u8> {
    let t = table(s1, s2);
    let (mut i, mut j) = (s1.len(), s2.len());
    let mut out = Vec::new();
    while i > 0 && j > 0 {
        if s1[i - 1] == s2[j - 1] {
            out.push(s1[i - 1]);
            i -= 1;
            j -= 1;
        } else if t[i - 1][j] >= t[i][j - 1] {
            i -= 1;
        } else {
            j -= 1;
        }
    }
    out.reverse();
    out
}

/// Solo la lunghezza, con due righe: O(m) spazio.
pub fn length_two_rows(s1: &[u8], s2: &[u8]) -> usize {
    let m = s2.len();
    let (mut prev, mut cur) = (vec![0usize; m + 1], vec![0usize; m + 1]);
    for &c in s1 {
        for j in 1..=m {
            cur[j] = if c == s2[j - 1] { 1 + prev[j - 1] } else { cur[j - 1].max(prev[j]) };
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[m]
}

pub fn is_subsequence(sub: &[u8], s: &[u8]) -> bool {
    let mut it = s.iter();
    sub.iter().all(|c| it.any(|x| x == c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_example() {
        let (s1, s2) = (b"ABCBDAB", b"BDCABA");
        let t = table(s1, s2);
        assert_eq!(t[7][6], 4);
        // prima riga (A) e seconda riga (B) della lavagna
        assert_eq!(t[1], vec![0, 0, 0, 0, 1, 1, 1]);
        assert_eq!(t[2], vec![0, 1, 1, 1, 1, 2, 2]);
        assert_eq!(t[3], vec![0, 1, 1, 2, 2, 2, 2]);
        let l = one_lcs(s1, s2);
        assert_eq!(l, b"BCBA");
        assert!(is_subsequence(b"BDAB", s1) && is_subsequence(b"BDAB", s2)); // l'altra della lavagna
        assert_eq!(length_two_rows(s1, s2), 4);
    }

    #[test]
    fn random_vs_brute() {
        let mut s = 21u64;
        for _ in 0..300 {
            let mut genera = |len: usize| -> Vec<u8> { (0..len).map(|_| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; b"ABC"[(s % 3) as usize] }).collect() };
            let a = genera(7);
            let b = genera(6);
            // forza bruta: la più lunga sottosequenza di a che è sottosequenza di b
            let brute = (0u32..1 << a.len())
                .map(|mask| (0..a.len()).filter(|&i| mask >> i & 1 == 1).map(|i| a[i]).collect::<Vec<u8>>())
                .filter(|sub| is_subsequence(sub, &b))
                .map(|sub| sub.len())
                .max()
                .unwrap();
            assert_eq!(table(&a, &b)[a.len()][b.len()], brute);
            assert_eq!(length_two_rows(&a, &b), brute);
            let l = one_lcs(&a, &b);
            assert_eq!(l.len(), brute);
            assert!(is_subsequence(&l, &a) && is_subsequence(&l, &b));
        }
    }
}
