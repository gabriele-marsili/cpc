//! Cheat sheet Rust: ogni blocco è incluso nel PDF e compila (cargo test).
#![allow(unused_variables, unused_mut, dead_code)]
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

#[test]
fn vettori() {
// inizio:cs_vec
let mut v: Vec<i64> = Vec::new();   // vuoto
let mut w = vec![0i64; 5];          // [0, 0, 0, 0, 0]
v.push(3); v.push(1); v.push(2);    // v = [3, 1, 2]
let n = v.len();                    // usize! gli indici sono sempre usize
let ultimo = v.last();              // Option<&i64>: Some(&2), None se vuoto
let x = v.pop();                    // Option<i64>: toglie e restituisce l'ultimo
v.sort();                           // crescente (sort_unstable è un po' più veloce)
v.sort_by_key(|&x| Reverse(x));     // decrescente
v.sort_by(|a, b| b.cmp(a));         // idem, con comparatore esplicito
v.reverse(); v.swap(0, 1);
v.dedup();                          // toglie i duplicati CONSECUTIVI (prima ordina)
let s: &[i64] = &v[0..1];           // slice: vista su una parte, [0, 1) escluso 1
let m = *v.iter().max().unwrap();   // max/min restituiscono Option<&T>
let pos = v.binary_search(&3);      // Ok(i) se c'è, Err(dove_inserirlo) se no
let k = v.partition_point(|&x| x < 3); // primo indice con x >= 3 (v ordinato)
let mat = vec![vec![0u64; 4]; 3];   // matrice 3 x 4: mat[i][j]
// fine:cs_vec
}

#[test]
fn iteratori() {
let v = vec![4i64, -1, 7, 2];
// inizio:cs_iter
for x in &v { }                     // x: &i64 (prende in prestito, v resta usabile)
for &x in &v { }                    // x: i64  (pattern che "toglie" il &)
for i in 0..v.len() { }             // indici 0, 1, ..., n-1
for (i, &x) in v.iter().enumerate() { } // indice e valore insieme
for i in (0..v.len()).rev() { }     // all'indietro
for w in v.windows(2) { }           // w = &v[i..i+2] per ogni i: coppie consecutive

let somma: i64 = v.iter().sum();
let pos: Vec<i64> = v.iter().filter(|&&x| x > 0).copied().collect();
let quadrati: Vec<i64> = v.iter().map(|x| x * x).collect();
let quanti = v.iter().filter(|&&x| x == 7).count();
let pref: Vec<i64> = v.iter().scan(0, |s, &x| { *s += x; Some(*s) }).collect(); // somme prefisse
let tutti = v.iter().all(|&x| x < 10);
let qualcuno = v.iter().any(|&x| x < 0);
let dove = v.iter().position(|&x| x == 7);   // Option<usize>
let (imax, vmax) = v.iter().enumerate().max_by_key(|&(_, &x)| x).unwrap();
// fine:cs_iter
}

#[test]
fn mappe() {
let a = vec![5i64, 3, 5];
// inizio:cs_map
let mut freq: HashMap<i64, usize> = HashMap::new();
for &x in &a {
    *freq.entry(x).or_insert(0) += 1;   // il modo standard di contare
}
let f5 = freq.get(&5);                  // Option<&usize>
let f9 = freq.get(&9).copied().unwrap_or(0); // 0 se manca
if freq.contains_key(&3) { freq.remove(&3); }
freq.retain(|_, c| *c > 1);             // tiene solo le coppie per cui è true
for (k, c) in &freq { }

let mut visti: HashSet<i64> = HashSet::new();
let nuovo = visti.insert(4);            // true se non c'era

// BTree = ordinati: servono quando vuoi predecessore/successore
let mut s: BTreeSet<i64> = BTreeSet::new();
s.insert(10); s.insert(20); s.insert(30);
let succ = s.range(15..).next();        // primo >= 15: Some(&20)
let pred = s.range(..15).next_back();   // ultimo < 15: Some(&10)
let mut bm: BTreeMap<i64, usize> = BTreeMap::new();
let min = s.first(); let max = s.last();
// fine:cs_map
}

#[test]
fn code() {
// inizio:cs_code
let mut dq: VecDeque<usize> = VecDeque::new(); // coda a due estremi (sliding window!)
dq.push_back(1); dq.push_front(0);
let f = dq.front(); let b = dq.back();         // Option<&usize>
dq.pop_front(); dq.pop_back();

let mut heap = BinaryHeap::new();              // max-heap
heap.push(5); heap.push(9);
let top = heap.peek();                         // Some(&9)
let mut minheap = BinaryHeap::new();           // min-heap: avvolgi in Reverse
minheap.push(Reverse(5)); minheap.push(Reverse(9));
if let Some(Reverse(x)) = minheap.pop() { }    // x = 5

let mut stack: Vec<i64> = Vec::new();          // lo stack è un Vec
stack.push(1);
while let Some(t) = stack.pop() { }            // svuota lo stack
// fine:cs_code
}

// inizio:cs_struct
struct Fenwick {
    t: Vec<i64>,                   // campi
}
impl Fenwick {
    fn new(n: usize) -> Self {     // "costruttore": una funzione qualsiasi che restituisce Self
        Fenwick { t: vec![0; n + 1] }
    }
    fn len(&self) -> usize {       // &self: legge soltanto
        self.t.len() - 1
    }
    fn add(&mut self, i: usize, v: i64) { // &mut self: modifica la struttura
        self.t[i] += v;
    }
}
// uso:  let mut f = Fenwick::new(10);  f.add(3, 5);  f.len()
// fine:cs_struct

#[test]
fn numeri() {
let a: Vec<i64> = vec![1, 2];
let (i, j) = (3usize, 1usize);
// inizio:cs_num
let n = a.len();                 // usize: senza segno!
// let d = j - i;                // j < i  =>  PANIC in debug ("attempt to subtract with overflow")
let d = j as i64 - i as i64;     // converti prima: -2
let d2 = i.abs_diff(j);          // |i - j| come usize, senza rischi
let x = (n as i64) * 3;          // `as` per convertire tra tipi numerici
let grande: u64 = 1 << 40;       // per prodotti grandi usa u64/i64, non i32
let p = 7u64.checked_mul(3);     // Option: None se va in overflow
let s = 5u64.saturating_sub(9);  // 0 invece di panic
let inf = i64::MAX;              // "infinito" per i minimi
let m = 7.max(3).min(5);         // max e min sono metodi
let meta = n / 2;                // divisione intera
let lsb = (12i64) & -(12i64);    // bit meno significativo: 4 (Fenwick!)
let bit = (12u64 >> 2) & 1;      // il bit 2 di 12
// fine:cs_num
}

// inizio:cs_fn
// slice in prestito (&[T]) come input: funziona con Vec, array e pezzi di Vec
fn somma(a: &[i64]) -> i64 { a.iter().sum() }
// modificare in place: &mut
fn azzera(a: &mut [i64]) { for x in a.iter_mut() { *x = 0; } }
// restituire "forse niente": Option
fn primo_negativo(a: &[i64]) -> Option<usize> { a.iter().position(|&x| x < 0) }
// funzione che prende una closure (il predicato della ricerca binaria)
fn conta<F: Fn(i64) -> bool>(a: &[i64], pred: F) -> usize {
    a.iter().filter(|&&x| pred(x)).count()
}
// chiamata: conta(&v, |x| x > 3)   -- la closure può usare variabili esterne
// fine:cs_fn

#[test]
fn opzioni() {
let v = vec![1i64];
// inizio:cs_opt
match v.first() {
    Some(&x) => println!("primo = {x}"),
    None => println!("vuoto"),
}
if let Some(x) = v.last() { }          // solo il caso Some
let x = v.first().copied().unwrap_or(0); // default se None
let y = v.first().unwrap();            // panic se None: solo se SEI SICURO
// in una funzione che restituisce Option:  let x = v.first()?;  (None -> esce)
// fine:cs_opt
}
