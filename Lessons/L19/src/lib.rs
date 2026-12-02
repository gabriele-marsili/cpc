//! L19 (lunedì 30/11/2026) — Programmazione dinamica, prima lezione.
//! Appunti: Lessons/L19/L19.pdf. Test: cargo test -p l19
//! Codice Python del prof dalla lavagna: Lessons/L19/prof/dp_board.py (eseguibile).
//!
//! - `fib`: [claude] Fibonacci ricorsivo (con il conteggio delle chiamate), top-down con memo, bottom-up,
//!   bottom-up in spazio O(1), potenza di matrice in O(log n) moltiplicazioni.
//! - `counting`: [claude] stringhe binarie senza due zeri consecutivi; tassellazioni 2×n con domino 1×2.
//! - `rod`: [claude] rod cutting (CLRS): forza bruta, top-down, bottom-up (il codice del prof), ricostruzione dei tagli.
//! - `dag`: [claude] cammino minimo/massimo da una sorgente in un DAG in ordine topologico, Θ(|V| + |E|).
//! I due compiti a voce (rod cutting come DAG, Facebook Robber) NON sono qui: sono E81-E82 in practice.

pub mod counting;
pub mod dag;
pub mod fib;
pub mod rod;
