//! L20 (mercoledì 02/12/2026) — Programmazione dinamica (2): i DAG come metodo, problemi classici.
//! Appunti: Lessons/L20/L20.pdf. Test: cargo test -p l20
//!
//! - `dag`: [claude] cammino più lungo/corto su un DAG in ordine topologico (come l19::dag), Θ(|V|+|E|).
//! - `rod_dag`: [claude] rod cutting come cammino più lungo (soluzione del compito di L19).
//! - `robber`: [claude] Facebook Robber: DAG completo Θ(n²), DAG potato con 2 archi per nodo Θ(n), ricorrenza O(1) spazio.
//! - `snakes`: [claude] Snakes and Ladders (esercizio dato a lezione): BFS sul grafo dei lanci.
//! - `min_cost_path`: [claude] cammino di costo minimo in una matrice (solo giù/destra), tabella e ricostruzione.
//! - `lcs`: [claude] longest common subsequence: tabella Θ(nm), ricostruzione, versione a due righe.

pub mod dag;
pub mod lcs;
pub mod min_cost_path;
pub mod robber;
pub mod rod_dag;
pub mod snakes;
