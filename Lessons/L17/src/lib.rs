//! L17 (lunedì 23/11/2026) — Static RMQ: ripasso, Solution #4 (alberi succinti, albero cartesiano), colored range queries.
//! Appunti: Lessons/L17/L17.pdf. Test: cargo test -p l17
//!
//! - `prof_blog`: codice del prof VERBATIM dalle note 2026 (sparse table, distinct colors) + test sui suoi numeri.
//! - `trees`: [claude] BP, LOUDS, 2 bit per nodo (forma di un albero).
//! - `cartesian`: [claude] albero cartesiano (ricorsivo come a lezione, e con lo stack), RMQ = LCA.
//! - `block_rmq`: [claude] Solution #4 completa, O(1) per query con tabelle per forma.
//! - `blocks3`: [claude] Solution #3, per l'esperimento proposto dal prof (bin `bench_rmq`).

pub mod block_rmq;
pub mod blocks3;
pub mod cartesian;
pub mod prof_blog;
pub mod trees;
