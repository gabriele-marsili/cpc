# Practice — L17 (23/11) — RMQ statico: alberi succinti, albero cartesiano, Solution #4, colori distinti

Esercizi per riscrivere da zero, in Rust, gli algoritmi della lezione. Le tracce sono in `src/lib.rs`
(una funzione per esercizio, con `todo!()` al posto del codice); i test confrontano il tuo codice con gli
esempi della lezione e con una forza bruta su input casuali.

```
cargo test -p practice_l17            # tutta la lezione
cargo test -p practice_l17 e70        # un esercizio
```

All'inizio i test falliscono (il `todo!()` va in panic): è normale. Quando passano, prova a dire a voce
complessità e correttezza; poi confronta con `soluzioni/lib.rs` (fuori dal crate, non viene compilato;
soluzioni scritte da Claude, non dal prof).

| # | Esercizio | Obiettivo | Rust che alleni |
|---|---|---|---|
| E69 | LOUDS: codifica e decodifica (`001 001 01 01 1 1 1`) | Θ(n), 2n − 1 bit | `VecDeque`, `Vec<bool>` |
| E70 | Albero cartesiano con uno stack | Θ(n) | stack con `Vec`, `while let` |
| E71 | Solution #4 "giocattolo": tabelle per forma del blocco | query O(1) | `HashMap::entry`, codici in `u64` |
| E72 | Colori distinti con un segment tree di insiemi (lo spunto del prof per la prossima lezione) | O(k log n) per query | `BTreeSet`, `extend` |

## Suggerimenti (solo se sei bloccato)

- **E69** Nella decodifica i figli di ogni nodo hanno id consecutivi: tieni un contatore `next` del prossimo id libero.
- **E70** Togli dallo stack solo gli elementi *strettamente* maggiori del nuovo: così a parità resta in alto il più a sinistra.
  L'ultimo elemento tolto diventa il figlio sinistro del nuovo; il nuovo diventa figlio destro di chi resta in cima.
- **E71** Il codice della forma: visita ricorsiva, `1` per "(", poi sinistro, `0` per ")", poi destro (2 bit per nodo);
  parti da `c = 1` per non perdere gli zeri iniziali. L'ultimo blocco va completato con `i64::MAX`.
- **E72** Perché Θ(n log n) spazio: ogni posizione compare negli insiemi dei log n + 1 nodi sul suo cammino verso la radice.
  Perché O(k log n): uno stesso colore può comparire in tutti gli O(log n) nodi canonici.
  (La soluzione Θ(k) con RMQ è nelle note del prof: prossima lezione.)
