//! L21 (lunedì 07/12/2026) — Programmazione dinamica (3): knapsack 0/1 e varianti. PROVVISORIA:
//! registrazione non ancora disponibile; contenuto dalle note di Octech (Lessons/L21/notes.md) e dagli
//! esempi delle slide del prof (Lessons/L20/dp_template.pdf, p. 20-27).
//! Appunti: Lessons/L21/L21.pdf. Test: cargo test -p l21
//!
//! - `knapsack`: [claude] 0/1 knapsack, tabella K(i, j) Θ(nC), ricostruzione, versione a una riga.
//! - `subset_sum`: [claude] subset sum (tabella booleana) e quanti sottoinsiemi (domande extra della slide).
//! - `coin_change`: [claude] in quanti modi si fa il resto (monete ripetibili).
//! - `fractional`: [claude] knapsack frazionario, greedy sul rapporto v/w.
//! - `pairs`: [claude] Pairs of Coins: solo forza bruta (a lezione: solo l'enunciato, nelle tue note).

pub mod coin_change;
pub mod fractional;
pub mod knapsack;
pub mod pairs;
pub mod subset_sum;
