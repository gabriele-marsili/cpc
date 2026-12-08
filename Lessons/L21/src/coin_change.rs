//! [claude] Coin change: in quanti modi si fanno k euro con monete di valori c_1..c_n, ognuna usabile
//! quante volte si vuole (conta i multinsiemi: 1+2 e 2+1 sono lo stesso modo).
//! M(i, k) = modi con le prime i monete: M(i-1, k) (non uso la moneta i) + M(i, k - c_i) (la uso almeno
//! una volta: STESSA riga, perché posso usarla ancora). M(i, 0) = 1, M(0, k > 0) = 0. Θ(nk).
//! Nota: nelle tue note la formula ha M(i-1, k - c_i) (riga sopra): quello conta i sottoinsiemi con
//! ogni moneta al più una volta, cioè subset sum contato. La spiegazione sotto ("guardo nella stessa riga")
//! è quella giusta.

pub fn table(coins: &[usize], k: usize) -> Vec<Vec<u64>> {
    let n = coins.len();
    let mut m = vec![vec![0u64; k + 1]; n + 1];
    m[0][0] = 1;
    for i in 1..=n {
        for x in 0..=k {
            m[i][x] = m[i - 1][x] + if x >= coins[i - 1] { m[i][x - coins[i - 1]] } else { 0 };
        }
    }
    m
}

pub fn ways(coins: &[usize], k: usize) -> u64 {
    table(coins, k)[coins.len()][k]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slide_example() {
        let t = table(&[1, 2, 5, 10], 10);
        assert_eq!(t[4][10], 11);
        assert_eq!(t[1], vec![1; 11]); // solo monete da 1: un modo per ogni k
        assert_eq!(t[2], vec![1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6]);
        assert_eq!(t[3], vec![1, 1, 2, 2, 3, 4, 5, 6, 7, 8, 10]);
        // la formula "riga sopra" darebbe un altro numero: 10 = 10 = 5+2+1+... solo con monete distinte
        let wrong = crate::subset_sum::count(&[1, 2, 5, 10], 10);
        assert_eq!(wrong, 1);
    }

    #[test]
    fn random_vs_brute() {
        fn brute(c: &[usize], k: usize) -> u64 {
            match c.split_first() {
                None => (k == 0) as u64,
                Some((&first, rest)) => (0..=k / first).map(|t| brute(rest, k - t * first)).sum(),
            }
        }
        let mut r = 13u64;
        for n in 1..5 {
            let c: Vec<usize> = (0..n).map(|_| { r ^= r << 13; r ^= r >> 7; r ^= r << 17; 1 + (r % 7) as usize }).collect();
            for k in 0..40 {
                assert_eq!(ways(&c, k), brute(&c, k), "c={c:?} k={k}");
            }
        }
    }
}
