//! [claude] Fibonacci: F0 = 0, F1 = 1, Fn = Fn-1 + Fn-2. Tutte le versioni della lezione.

/// Ricorsione diretta, come `Fib` sulla lavagna. Restituisce (Fn, numero di chiamate).
/// T(n) = T(n-1) + T(n-2) + O(1): esponenziale. Le chiamate sono esattamente 2 F(n+1) - 1.
pub fn naive(n: u32) -> (u64, u64) {
    if n <= 1 {
        return (n as u64, 1);
    }
    let (a, ca) = naive(n - 1);
    let (b, cb) = naive(n - 2);
    (a + b, ca + cb + 1)
}

/// Top-down con memoizzazione (`FibMemo`): ogni sottoproblema si calcola una volta. Θ(n) tempo e spazio.
/// Restituisce anche il numero di chiamate: 2n - 1 per n >= 1 (la catena n, n-1, ..., 1 più un figlio
/// destro-foglia per ogni nodo con n >= 2).
pub fn memo(n: usize) -> (u64, u64) {
    fn go(n: usize, m: &mut Vec<Option<u64>>, calls: &mut u64) -> u64 {
        *calls += 1;
        if n <= 1 {
            return n as u64;
        }
        if m[n].is_none() {
            let v = go(n - 1, m, calls) + go(n - 2, m, calls);
            m[n] = Some(v);
        }
        m[n].unwrap()
    }
    let mut m = vec![None; n + 1];
    let mut calls = 0;
    let v = go(n, &mut m, &mut calls);
    (v, calls)
}

/// Bottom-up (`FibBU`): la ricorrenza con le parentesi quadre al posto delle tonde. Θ(n) tempo e spazio.
pub fn bottom_up(n: usize) -> u64 {
    let mut m = vec![0u64; n + 1];
    if n >= 1 {
        m[1] = 1;
    }
    for i in 2..=n {
        m[i] = m[i - 1] + m[i - 2];
    }
    m[n]
}

/// "Do we need the whole array?" No: servono solo gli ultimi due valori. Θ(n) tempo, O(1) spazio.
pub fn two_vars(n: usize) -> u64 {
    let (mut a, mut b) = (0u64, 1u64); // a = F(i), b = F(i+1)
    for _ in 0..n {
        // wrapping: b = F(n+1) può non stare in u64 anche quando F(n) ci sta (n = 93)
        (a, b) = (b, a.wrapping_add(b));
    }
    a
}

type Mat = [[u64; 2]; 2];

fn mul(x: &Mat, y: &Mat, m: u64) -> Mat {
    let mut z = [[0u64; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            for k in 0..2 {
                // in u128: con m vicino a 2^64 anche la somma di due resti può traboccare
                z[i][j] = ((z[i][j] as u128 + x[i][k] as u128 * y[k][j] as u128) % m as u128) as u64;
            }
        }
    }
    z
}

/// A = [[1,1],[1,0]] = [[F2,F1],[F1,F0]], A^n = [[F(n+1),F(n)],[F(n),F(n-1)]].
/// A^n per quadrati successivi (A^n = A^(n/2) A^(n/2), per n dispari un A in più): O(log n)
/// moltiplicazioni 2×2. Modulo `m`, perché i numeri crescono esponenzialmente (il prof: "assuming
/// the multiplications are cheap, not true in general").
pub fn matrix(n: u64, m: u64) -> u64 {
    fn pow(a: &Mat, e: u64, m: u64) -> Mat {
        if e == 0 {
            return [[1 % m, 0], [0, 1 % m]];
        }
        let h = pow(a, e / 2, m);
        let h2 = mul(&h, &h, m);
        if e % 2 == 0 { h2 } else { mul(&h2, a, m) }
    }
    pow(&[[1, 1], [1, 0]], n, m)[0][1]
}

#[cfg(test)]
mod tests {
    use super::*;

    const F: [u64; 11] = [0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55];

    #[test]
    fn table_of_the_board() {
        for n in 0..=10 {
            assert_eq!(naive(n as u32).0, F[n]);
            assert_eq!(memo(n).0, F[n]);
            assert_eq!(bottom_up(n), F[n]);
            assert_eq!(two_vars(n), F[n]);
            assert_eq!(matrix(n as u64, u64::MAX), F[n]);
        }
    }

    #[test]
    fn number_of_calls() {
        // naive: proporzionale a F(n) stesso (2 F(n+1) - 1); memo: lineare
        for n in 1..25u32 {
            assert_eq!(naive(n).1, 2 * two_vars(n as usize + 1) - 1);
            assert_eq!(memo(n as usize).1, 2 * n as u64 - 1);
        }
    }

    #[test]
    fn big_n() {
        assert_eq!(bottom_up(90), two_vars(90));
        assert_eq!(two_vars(93), 12200160415121876738); // l'ultimo che sta in u64
        assert_eq!(matrix(93, u64::MAX), 12200160415121876738 % u64::MAX);
        let p = 1_000_000_007;
        // confronto modulo p con la versione lineare modulo p
        let (mut a, mut b) = (0u64, 1u64);
        for _ in 0..100_000 {
            (a, b) = (b, (a + b) % p);
        }
        assert_eq!(matrix(100_000, p), a);
    }
}
