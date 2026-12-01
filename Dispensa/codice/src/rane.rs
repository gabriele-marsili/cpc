//! Cap. 9 "Frogs and Mosquitoes" (L9): dynamic 1D point location con due BST.
use std::collections::BTreeMap;

// inizio:rane
/// rane[i] = (x, t), zanzare in ordine di arrivo = (b, a). Restituisce per ogni rana
/// (zanzare mangiate, lunghezza finale della lingua). Theta((n+m) log(n+m)).
pub fn rane_e_zanzare(rane: &[(i64, i64)], zanzare: &[(i64, i64)]) -> Vec<(usize, i64)> {
    let n = rane.len();
    let x: Vec<i64> = rane.iter().map(|r| r.0).collect();
    let mut lingua: Vec<i64> = rane.iter().map(|r| r.1).collect();
    let mut mangiate = vec![0usize; n];

    // BST 1: rane vive, chiave = inizio (eventualmente tagliato) -> id. Intervalli DISGIUNTI.
    let mut bst: BTreeMap<i64, usize> = BTreeMap::new();
    // Preprocessing: per x crescente, elimina le rane contenute e taglia le sovrapposizioni.
    let mut ordine: Vec<usize> = (0..n).collect();
    ordine.sort_by_key(|&i| x[i]);
    let mut fine_corrente = i64::MIN;
    for i in ordine {
        let fine = x[i] + lingua[i];
        if fine <= fine_corrente {
            continue; // contenuta in una rana più a sinistra: non mangerà mai
        }
        bst.insert(x[i].max(fine_corrente + 1), i); // taglia l'inizio se si sovrappone
        fine_corrente = fine;
    }

    // BST 2: zanzare in attesa, posizione -> dimensioni (più zanzare nello stesso punto)
    let mut attesa: BTreeMap<i64, Vec<i64>> = BTreeMap::new();

    for &(b, a) in zanzare {
        // predecessore: la rana con l'inizio più grande <= b
        let chi = bst.range(..=b).next_back().map(|(&s, &id)| (s, id));
        match chi {
            Some((inizio, id)) if x[id] + lingua[id] >= b => {
                // id mangia la zanzara e forse molte altre (in cascata)
                let mut cibo = a;
                loop {
                    lingua[id] += cibo;
                    mangiate[id] += 1;
                    let fine = x[id] + lingua[id];
                    // la lingua è cresciuta: sistema le rane successive
                    while let Some((&s, &id2)) = bst.range(inizio + 1..).next() {
                        // (inizio + 1: la chiave di id può essere > x[id] se era stata tagliata)
                        if s > fine {
                            break; // non si sovrappone: fine
                        }
                        bst.remove(&s);
                        if x[id2] + lingua[id2] > fine {
                            bst.insert(fine + 1, id2); // sovrapposta in parte: taglia e stop
                            break;
                        } // altrimenti era coperta del tutto: resta eliminata, e si continua
                    }
                    // c'è una zanzara in attesa che ora la lingua raggiunge?
                    let prossima = attesa.range(x[id]..=fine).next().map(|(&p, _)| p);
                    match prossima {
                        Some(p) => {
                            let v = attesa.get_mut(&p).unwrap();
                            cibo = v.pop().unwrap();
                            if v.is_empty() {
                                attesa.remove(&p);
                            }
                        }
                        None => break,
                    }
                }
            }
            _ => attesa.entry(b).or_default().push(a), // nessuno la raggiunge: aspetta
        }
    }
    (0..n).map(|i| (mangiate[i], lingua[i])).collect()
}
// fine:rane

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    fn brute(rane: &[(i64, i64)], zanzare: &[(i64, i64)]) -> Vec<(usize, i64)> {
        let mut t: Vec<i64> = rane.iter().map(|r| r.1).collect();
        let mut c = vec![0; rane.len()];
        let mut attesa: Vec<(i64, i64)> = vec![];
        for &z in zanzare {
            attesa.push(z);
            loop {
                let mut fatto = false;
                attesa.sort();
                for k in 0..attesa.len() {
                    let (b, a) = attesa[k];
                    if let Some(i) = (0..rane.len())
                        .filter(|&i| rane[i].0 <= b && b <= rane[i].0 + t[i])
                        .min_by_key(|&i| rane[i].0)
                    {
                        t[i] += a;
                        c[i] += 1;
                        attesa.remove(k);
                        fatto = true;
                        break;
                    }
                }
                if !fatto { break; }
            }
        }
        c.into_iter().zip(t).collect()
    }
    #[test]
    fn esempio_cf_e_random() {
        let r = [(10, 2), (15, 0), (6, 1), (0, 1)];
        let z = [(110, 10), (1, 1), (6, 0), (15, 10), (14, 100), (12, 2)];
        assert_eq!(rane_e_zanzare(&r, &z), vec![(3, 114), (1, 10), (1, 1), (1, 2)]);
        let mut g = Rng(21);
        for _ in 0..3000 {
            let n = 1 + g.below(5) as usize;
            let mut xs: Vec<i64> = (0..30).collect();
            for i in 0..30 { let j = g.below(30) as usize; xs.swap(i, j); }
            let r: Vec<(i64, i64)> = (0..n).map(|i| (xs[i], g.below(5) as i64)).collect();
            let m = g.below(7) as usize;
            let z: Vec<(i64, i64)> = (0..m).map(|_| (g.below(40) as i64, g.below(6) as i64)).collect();
            assert_eq!(rane_e_zanzare(&r, &z), brute(&r, &z), "{r:?} {z:?}");
        }
    }
}
