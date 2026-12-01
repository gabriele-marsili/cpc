//! Cap. 10 "Prefix sums" (L9, L10).

// inizio:psum
/// p[i] = a[0] + ... + a[i-1], con p[0] = 0 (lunghezza n + 1).
/// Così la somma di a[l..r] (r escluso) è p[r] - p[l], senza casi speciali.
pub fn prefix_sums(a: &[i64]) -> Vec<i64> {
    let mut p = vec![0i64; a.len() + 1];
    for i in 0..a.len() {
        p[i + 1] = p[i] + a[i];
    }
    p
}
// fine:psum

// inizio:ilya
/// Ilya and Queries (CF 313B): quante k in [i, j) hanno s[k] == s[k+1]? (0-based)
pub struct Ilya {
    p: Vec<i64>, // prefix sums del vettore binario b[k] = (s[k] == s[k+1])
}
impl Ilya {
    pub fn new(s: &str) -> Self {
        let c = s.as_bytes();
        let b: Vec<i64> = (0..c.len().saturating_sub(1))
            .map(|k| if c[k] == c[k + 1] { 1 } else { 0 })
            .collect();
        Ilya { p: prefix_sums(&b) }
    }
    pub fn query(&self, i: usize, j: usize) -> i64 {
        self.p[j] - self.p[i] // uni in b[i..j]
    }
}
// fine:ilya

// inizio:freq
/// Frequenze delle posizioni: quante query [l, r] (0-based, inclusi) coprono ogni posizione.
/// Il trucco +1/-1: b[l] += 1, b[r+1] -= 1, poi prefix sums. Theta(n + m).
pub fn frequenze(n: usize, query: &[(usize, usize)]) -> Vec<i64> {
    let mut b = vec![0i64; n + 1]; // una cella in più: r + 1 può valere n
    for &(l, r) in query {
        b[l] += 1;
        b[r + 1] -= 1; // ferma la propagazione DOPO la fine
    }
    let mut f = vec![0i64; n];
    let mut s = 0;
    for i in 0..n {
        s += b[i];
        f[i] = s;
    }
    f
}
// fine:freq

// inizio:little
/// Little Girl and Maximum Sum (CF 276C): permuta a per massimizzare la somma delle query.
pub fn little_girl(a: &[i64], query: &[(usize, usize)]) -> i64 {
    let mut f = frequenze(a.len(), query);
    let mut v = a.to_vec();
    f.sort_unstable();
    v.sort_unstable(); // il più grande con il più frequente, il secondo con il secondo, ...
    v.iter().zip(f.iter()).map(|(x, c)| x * c).sum()
}
// fine:little

// inizio:ways
/// Number of Ways (CF 466C): in quanti modi si divide a in 3 parti non vuote di somma uguale?
pub fn number_of_ways(a: &[i64]) -> u64 {
    let n = a.len();
    let s: i64 = a.iter().sum();
    if n < 3 || s % 3 != 0 {
        return 0;
    }
    let t = s / 3;
    // rossi[i] = quante posizioni k >= i hanno somma del suffisso a[k..] == t
    let mut rossi = vec![0u64; n + 1];
    let mut suff = 0;
    for k in (0..n).rev() {
        suff += a[k];
        rossi[k] = rossi[k + 1] + if suff == t { 1 } else { 0 };
    }
    let (mut ris, mut pref) = (0u64, 0i64);
    for i in 0..n - 2 {
        pref += a[i];
        if pref == t {
            ris += rossi[i + 2]; // la terza parte inizia almeno 2 dopo: la parte centrale non è vuota
        }
    }
    ris
}
// fine:ways

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    #[test]
    fn tutto() {
        assert_eq!(Ilya::new("abbabba").query(1, 5), 2);
        assert_eq!(frequenze(5, &[(1, 3), (0, 2), (1, 4)]), vec![1, 3, 3, 2, 1]);
        assert_eq!(little_girl(&[5, 2, 4, 1, 3], &[(0, 4), (1, 2), (1, 2)]), 33);
        assert_eq!(number_of_ways(&[1, 2, 3, 0, 3]), 2);
        assert_eq!(number_of_ways(&[0]), 0);
        let mut g = Rng(8);
        for _ in 0..2000 {
            let n = 1 + g.below(9) as usize;
            let a: Vec<i64> = (0..n).map(|_| g.below(5) as i64 - 2).collect();
            let mut b = 0;
            for i in 1..n { for j in i + 1..n {
                let (x, y, z): (i64, i64, i64) = (a[..i].iter().sum(), a[i..j].iter().sum(), a[j..].iter().sum());
                if x == y && y == z { b += 1 }
            } }
            assert_eq!(number_of_ways(&a), b, "{a:?}");
            let p = prefix_sums(&a);
            let (l, r) = (g.below(n as u64) as usize, g.below(n as u64) as usize);
            let (l, r) = (l.min(r), l.max(r));
            assert_eq!(p[r] - p[l], a[l..r].iter().sum::<i64>());
        }
    }
}
