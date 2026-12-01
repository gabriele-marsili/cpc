//! Cap. "Binary search for the answer" (L6, L7).

// inizio:ultimo_vero
/// Il "modello" da ricordare (codice del prof, blog): pred è monotono su [lo, hi):
///     true true ... true false ... false
/// restituisce l'ULTIMO valore per cui pred è vero (None se pred è sempre falso).
pub fn ultimo_vero(mut lo: u64, mut hi: u64, pred: impl Fn(u64) -> bool) -> Option<u64> {
    let mut ans = None;
    while lo < hi {
        // invariante: la risposta (se non è già in ans) sta in [lo, hi)
        let mid = lo + (hi - lo) / 2; // NON (lo + hi) / 2: può andare in overflow
        if pred(mid) {
            ans = Some(mid); // mid va bene: ricordalo...
            lo = mid + 1; // ...e cerca qualcosa di più grande a destra
        } else {
            hi = mid; // mid non va bene: la risposta è a sinistra (hi è escluso)
        }
    }
    ans
}
// fine:ultimo_vero

// inizio:primo_vero
/// Simmetrico: pred è  false ... false true ... true  su [lo, hi);
/// restituisce il PRIMO valore vero (None se pred è sempre falso).
pub fn primo_vero(mut lo: u64, mut hi: u64, pred: impl Fn(u64) -> bool) -> Option<u64> {
    let mut ans = None;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if pred(mid) {
            ans = Some(mid);
            hi = mid; // va bene: cerca qualcosa di più piccolo a sinistra
        } else {
            lo = mid + 1;
        }
    }
    ans
}
// fine:primo_vero

// inizio:prima_occ
/// Esempio "classico" con il modello: prima posizione con a[i] >= key (lower bound).
pub fn lower_bound(a: &[i64], key: i64) -> usize {
    // pred(i) = a[i] >= key  è  F F ... F T T ... T  perché a è ordinato
    primo_vero(0, a.len() as u64, |i| a[i as usize] >= key).map_or(a.len(), |i| i as usize)
}
// fine:prima_occ

// inizio:sd_pred
/// Social distancing, il predicato: si possono piazzare c persone sugli intervalli
/// (ordinati e disgiunti, estremi inclusi) con distanza minima >= d?  Greedy, Theta(n + c).
pub fn si_puo(iv: &[(u64, u64)], c: usize, d: u64) -> bool {
    let mut piazzate = 0;
    let mut prossimo = iv[0].0; // il primo punto in cui posso mettere la prossima persona
    for &(a, b) in iv {
        let mut p = prossimo.max(a); // se `prossimo` cade prima dell'intervallo, salta al suo inizio
        while p <= b {
            piazzate += 1; // metto una persona in p
            if piazzate == c {
                return true;
            }
            p += d; // la successiva almeno d più avanti
        }
        prossimo = p;
    }
    false
}
// fine:sd_pred

// inizio:sd
/// Social distancing: la massima distanza minima d* (c >= 2). None se i punti non bastano.
pub fn social_distancing(iv: &mut [(u64, u64)], c: usize) -> Option<u64> {
    iv.sort(); // le coppie si ordinano per il primo elemento (poi il secondo)
    let ell = iv.last()?.1 - iv[0].0; // lunghezza della retta usata
    // d* <= ell / (c - 1): c persone, c - 1 "buchi", ognuno lungo almeno d*
    ultimo_vero(1, ell / (c as u64 - 1) + 1, |d| si_puo(iv, c, d))
}
// fine:sd

// inizio:auto
/// Auto e carburante (L6 enunciato, L7 soluzione). d[i] = km del tratto i (n+1 tratti),
/// f[i] = litri al punto i (n punti), cons = litri/km. Minimo G iniziale per arrivare.
pub fn min_carburante(d: &[u64], f: &[u64], cons: u64) -> u64 {
    // pred(G) = "con G litri arrivo": F F ... F T T ... T  (più benzina non fa mai male)
    let arrivo = |g: u64| -> bool {
        let mut tank = g;
        for i in 0..d.len() {
            let serve = cons * d[i];
            if tank < serve {
                return false; // a secco nel tratto i
            }
            tank -= serve;
            if i < f.len() {
                tank += f[i]; // rifornimento al punto i
            }
        }
        true
    };
    let max = cons * d.iter().sum::<u64>(); // con tutto il consumo totale arrivo di sicuro
    primo_vero(0, max + 1, arrivo).unwrap()
}
// fine:auto

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    fn brute_sd(iv: &[(u64, u64)], c: usize) -> Option<u64> {
        let mut best = None;
        for d in 1..=200 {
            if si_puo_brute(iv, c, d) { best = Some(d) }
        }
        best
    }
    // forza bruta vera: prova tutti i sottoinsiemi di punti
    fn si_puo_brute(iv: &[(u64, u64)], c: usize, d: u64) -> bool {
        let pts: Vec<u64> = iv.iter().flat_map(|&(a, b)| a..=b).collect();
        let mut sel: Vec<u64> = vec![];
        fn rec(p: &[u64], i: usize, c: usize, d: u64, sel: &mut Vec<u64>) -> bool {
            if sel.len() == c { return true }
            if i == p.len() { return false }
            if sel.last().map_or(true, |&l| p[i] >= l + d) {
                sel.push(p[i]);
                if rec(p, i + 1, c, d, sel) { return true }
                sel.pop();
            }
            rec(p, i + 1, c, d, sel)
        }
        rec(&pts, 0, c, d, &mut sel)
    }

    #[test]
    fn modelli() {
        let a = [1, 3, 3, 3, 7, 9];
        for key in 0..11 {
            assert_eq!(lower_bound(&a, key), a.iter().position(|&x| x >= key).unwrap_or(a.len()));
        }
        assert_eq!(ultimo_vero(0, 100, |x| x * x <= 50), Some(7));
        assert_eq!(ultimo_vero(0, 100, |_| false), None);
        assert_eq!(primo_vero(0, 100, |x| x >= 42), Some(42));
    }

    #[test]
    fn social() {
        assert_eq!(social_distancing(&mut vec![(0, 2), (4, 7), (9, 9)], 5), Some(2));
        assert_eq!(social_distancing(&mut vec![(1, 1), (4, 5), (9, 12), (14, 16)], 2), Some(15));
        let mut r = Rng(3);
        for _ in 0..1500 {
            let n = 1 + r.below(4) as usize;
            let mut iv = vec![];
            let mut x = r.below(3);
            for _ in 0..n {
                let a = x;
                let b = a + r.below(4);
                iv.push((a, b));
                x = b + 1 + r.below(5);
            }
            let c = 2 + r.below(4) as usize;
            let tot: u64 = iv.iter().map(|&(a, b)| b - a + 1).sum();
            let exp = if (tot as usize) < c { None } else { brute_sd(&iv, c) };
            assert_eq!(social_distancing(&mut iv.clone(), c), exp, "{iv:?} {c}");
        }
    }

    #[test]
    fn auto() {
        assert_eq!(min_carburante(&[3, 4, 2], &[1, 5], 1), 6);
        let mut r = Rng(19);
        for _ in 0..3000 {
            let n = r.below(6) as usize;
            let d: Vec<u64> = (0..=n).map(|_| r.below(10)).collect();
            let f: Vec<u64> = (0..n).map(|_| r.below(15)).collect();
            let cons = 1 + r.below(3);
            let (mut used, mut got, mut need) = (0u64, 0u64, 0u64);
            for i in 0..=n {
                used += cons * d[i];
                need = need.max(used.saturating_sub(got));
                if i < n { got += f[i] }
            }
            assert_eq!(min_carburante(&d, &f, cons), need);
        }
    }
}

#[cfg(test)]
mod esempio_dispensa {
    use super::*;
    #[test]
    fn esempio() {
        let iv = [(0, 4), (6, 7), (11, 15)];
        for d in 1..=6 { println!("d={d} {}", si_puo(&iv, 4, d)); }
        assert_eq!(social_distancing(&mut iv.to_vec(), 4), Some(4));
        // il limite l/c detto a lezione sarebbe sbagliato: [0,10], c = 2 -> d* = 10 > 10/2
        assert_eq!(social_distancing(&mut vec![(0, 10)], 2), Some(10));
    }
}
