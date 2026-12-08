//! Codice della dispensa CPC. Ogni funzione è inclusa nel PDF tra i marcatori
//! `// inizio:NOME` e `// fine:NOME`, quindi quello che leggi nel PDF è codice
//! che compila e passa i test: `cargo test -p dispensa`.
#[cfg(test)]
pub mod cheatsheet;
pub mod basi;
pub mod maggioranza;
pub mod ricerca_binaria;
pub mod due_puntatori;
pub mod sweep_line;
pub mod rane;
pub mod prefix;
pub mod fenwick;
pub mod segment_tree;
pub mod mo;
pub mod rmq;
pub mod colori;
pub mod dp;
pub mod dp_dag;
pub mod zaino;

#[cfg(test)]
pub(crate) struct Rng(pub u64);
#[cfg(test)]
impl Rng {
    pub fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}
