//! [claude] L'esperimento proposto dal prof (L17, 14:13): sparse table vs Solution #3 (blocchi)
//! (+ Solution #4 a tabelle). `cargo run -p l17 --release --bin bench_rmq [n] [q]`
use l17::{block_rmq::BlockRmq, blocks3::Blocks3, prof_blog::SparseTable};
use std::time::Instant;

fn main() {
    let args: Vec<usize> = std::env::args().skip(1).filter_map(|x| x.parse().ok()).collect();
    let n = *args.first().unwrap_or(&(1 << 22));
    let q = *args.get(1).unwrap_or(&5_000_000);
    let mut s = 0x9E3779B97F4A7C15u64;
    let mut rnd = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s };
    let a: Vec<i64> = (0..n).map(|_| (rnd() % 1_000_000_000) as i64).collect();
    let qs: Vec<(usize, usize)> = (0..q).map(|_| { let i = rnd() as usize % n; (i, i + rnd() as usize % (n - i)) }).collect();

    let t = Instant::now(); let st = SparseTable::new(&a); let b1 = t.elapsed();
    let t = Instant::now(); let b3 = Blocks3::new(&a); let st3 = SparseTable::new(b3.vals()); let b2 = t.elapsed();
    let t = Instant::now(); let b4 = BlockRmq::new(&a); let bb = t.elapsed();

    let (mut c1, mut c2, mut c3) = (0usize, 0usize, 0usize);
    let t = Instant::now(); for &(i, j) in &qs { c1 = c1.wrapping_add(st.rmq(i, j)); } let q1 = t.elapsed();
    let t = Instant::now(); for &(i, j) in &qs { c2 = c2.wrapping_add(b3.rmq(&st3, i, j)); } let q2 = t.elapsed();
    let t = Instant::now(); for &(i, j) in &qs { c3 = c3.wrapping_add(b4.rmq(i, j)); } let q3 = t.elapsed();
    assert!(c1 == c2 && c2 == c3, "risposte diverse!");
    println!("n = {n}, {q} query casuali");
    println!("#2 sparse table   build {:>8.1?}  query {:>8.1?}  ({:.1} ns/query)", b1, q1, q1.as_nanos() as f64 / q as f64);
    println!("#3 blocchi log n   build {:>8.1?}  query {:>8.1?}  ({:.1} ns/query)", b2, q2, q2.as_nanos() as f64 / q as f64);
    println!("#4 tabelle forma   build {:>8.1?}  query {:>8.1?}  ({:.1} ns/query), forme = {}", bb, q3, q3.as_nanos() as f64 / q as f64, b4.distinct_shapes());
}
