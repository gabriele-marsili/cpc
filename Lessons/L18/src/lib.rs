//! L18 (mercoledì 25/11/2026) — RMQ come mattoncino: colored range queries; il problema dei salti
//! tra inversioni (Codeforces 2031D), solo impostato a lezione.
//! Appunti: Lessons/L18/L18.pdf. Test: cargo test -p l18
//!
//! - `prof_blog`: codice del prof VERBATIM dalle note 2026 (sparse table, distinct, group_max) + test sui suoi numeri.
//! - `colored`: [claude] le soluzioni discusse a lezione: forza bruta, segment tree di insiemi Θ(k log n),
//!   e la visita "albero cartesiano costruito al volo" con il conteggio delle chiamate (≤ 2k + 1).
//! - `jumps`: [claude] salti tra inversioni: forza bruta (BFS), l'idea rimasta aperta a lezione e perché da sola non basta.

pub mod colored;
pub mod jumps;
pub mod prof_blog;
