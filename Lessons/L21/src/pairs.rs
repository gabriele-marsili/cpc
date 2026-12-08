//! [claude] Pairs of Coins (slide L20 p. 27; a lezione L21, dalle tue note, solo l'enunciato).
//! n coppie (c1_i, c2_i): scegli k monete di valore totale massimo; c2_i si può prendere solo se è
//! preso anche c1_i. Qui solo la forza bruta, per controllare le soluzioni che verranno (#1-#3 nelle slide).

pub fn brute(c1: &[u64], c2: &[u64], k: usize) -> Option<u64> {
    let n = c1.len();
    // per ogni coppia: 0 = niente, 1 = solo c1, 2 = entrambe
    let mut best = None;
    let total = 3usize.pow(n as u32);
    for code in 0..total {
        let (mut x, mut cnt, mut val) = (code, 0, 0);
        for i in 0..n {
            match x % 3 {
                1 => { cnt += 1; val += c1[i]; }
                2 => { cnt += 2; val += c1[i] + c2[i]; }
                _ => {}
            }
            x /= 3;
        }
        if cnt == k {
            best = Some(best.map_or(val, |b: u64| b.max(val)));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slide_example() {
        let (c1, c2) = ([10, 1, 3], [1, 20, 3]);
        assert_eq!(brute(&c1, &c2, 1), Some(10));
        assert_eq!(brute(&c1, &c2, 2), Some(21)); // 1 + 20: per prendere il 20 serve l'1
        assert_eq!(brute(&c1, &c2, 3), Some(31)); // 10 + 1 + 20
        assert_eq!(brute(&c1, &c2, 4), Some(34)); // 10 + 1 + 20 + 3
        assert_eq!(brute(&c1, &c2, 6), Some(38));
        assert_eq!(brute(&c1, &c2, 7), None);
    }
}
