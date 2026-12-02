//! [claude] Rod cutting (dal Cormen): sbarra di lunghezza n, un pezzo di lunghezza l vale p[l];
//! tagli che massimizzano il ricavo. p[0] = 0 non è usato.
//! R(0) = 0, R(n) = max_{1 <= l <= n} ( R(n - l) + p[l] )  ("fissa l'ultimo pezzo, prova tutte le lunghezze").

/// Forza bruta: tutte le 2^(n-1) composizioni di n (ogni punto intero interno: tagliato o no).
pub fn brute(p: &[u64], n: usize) -> u64 {
    if n == 0 {
        return 0;
    }
    (0u64..1 << (n - 1))
        .map(|mask| {
            let (mut last, mut tot) = (0, 0);
            for pos in 1..=n {
                if pos == n || mask >> (pos - 1) & 1 == 1 {
                    tot += p[pos - last];
                    last = pos;
                }
            }
            tot
        })
        .max()
        .unwrap()
}

/// Top-down con memo: Θ(n^2).
pub fn top_down(p: &[u64], n: usize) -> u64 {
    fn go(p: &[u64], n: usize, m: &mut Vec<Option<u64>>) -> u64 {
        if n == 0 {
            return 0;
        }
        if let Some(v) = m[n] {
            return v;
        }
        let v = (1..=n).map(|l| go(p, n - l, m) + p[l]).max().unwrap();
        m[n] = Some(v);
        v
    }
    go(p, n, &mut vec![None; n + 1])
}

/// Bottom-up: il `rod(p, n)` della lavagna tradotto. Due cicli annidati: Θ(n^2).
/// Restituisce R[0..=n] e, per ogni i, la lunghezza dell'ultimo pezzo scelto ("la freccia" della lavagna).
pub fn bottom_up(p: &[u64], n: usize) -> (Vec<u64>, Vec<usize>) {
    let mut r = vec![0u64; n + 1];
    let mut last = vec![0usize; n + 1];
    for i in 1..=n {
        for l in 1..=i {
            if last[i] == 0 || r[i - l] + p[l] > r[i] { // last[i] == 0: il primo pezzo provato conta anche se vale 0
                r[i] = r[i - l] + p[l];
                last[i] = l;
            }
        }
    }
    (r, last)
}

/// "Then you compute the solution going backward": i pezzi, seguendo le frecce da n.
pub fn cuts(p: &[u64], n: usize) -> Vec<usize> {
    let (_, last) = bottom_up(p, n);
    let (mut i, mut out) = (n, Vec::new());
    while i > 0 {
        out.push(last[i]);
        i -= last[i];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: [u64; 9] = [0, 1, 5, 8, 9, 10, 17, 17, 20];

    #[test]
    fn table_of_the_board() {
        let (r, _) = bottom_up(&P, 8);
        assert_eq!(r, vec![0, 1, 5, 8, 10, 13, 17, 18, 22]);
        assert_eq!(top_down(&P, 8), 22);
        assert_eq!(brute(&P, 8), 22);
        let c = cuts(&P, 8);
        assert_eq!(c.iter().sum::<usize>(), 8);
        assert_eq!(c.iter().map(|&l| P[l]).sum::<u64>(), 22);
        // 22 = 2 + 6 (5 + 17); 13 = 2 + 3 (5 + 8); 10 = 2 + 2
        let mut c8 = c.clone();
        c8.sort();
        assert_eq!(c8, vec![2, 6]);
        let mut c5 = cuts(&P, 5);
        c5.sort();
        assert_eq!(c5, vec![2, 3]);
        assert_eq!(cuts(&P, 4), vec![2, 2]);
    }

    #[test]
    fn random_vs_brute() {
        let mut s = 19u64;
        for n in 1..14 {
            for _ in 0..20 {
                let p: Vec<u64> = (0..=n).map(|l| if l == 0 { 0 } else { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s % 30 }).collect();
                let want = brute(&p, n);
                assert_eq!(top_down(&p, n), want);
                assert_eq!(bottom_up(&p, n).0[n], want);
                assert_eq!(cuts(&p, n).iter().map(|&l| p[l]).sum::<u64>(), want);
            }
        }
    }
}
