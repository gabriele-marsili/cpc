# Practice — L20 (02/12) — DP con i DAG: Snakes and Ladders, Minimum Cost Path, LCS

Esercizi per riscrivere da zero, in Rust, gli algoritmi della lezione. Le tracce sono in `src/lib.rs`
(una funzione per esercizio, con `todo!()` al posto del codice); i test confrontano il tuo codice con gli
esempi della lezione e con una forza bruta su input casuali.

```
cargo test -p practice_l20            # tutta la lezione
cargo test -p practice_l20 e85        # un esercizio
```

All'inizio i test falliscono (il `todo!()` va in panic): è normale. Quando passano, prova a dire a voce
sottoproblemi, ricorrenza (o il DAG) e complessità; poi confronta con `soluzioni/lib.rs` (fuori dal crate,
non viene compilato; soluzioni scritte da Claude, non dal prof).

Rod cutting come DAG e Facebook Robber (i compiti di L19, risolti in L20) sono già E81 ed E82 in `Lessons/L19/practice`.

| # | Esercizio | Obiettivo | Rust che alleni |
|---|---|---|---|
| E83 | Snakes and Ladders (l'esercizio lasciato dal prof) | Θ(n) | `VecDeque`, BFS |
| E84 | Minimum Cost Path con le celle del cammino | Θ(nm) | tabelle 2D, `match` su tuple |
| E85 | LCS: lunghezza e una sottosequenza | Θ(nm) | `&[u8]`, ricostruzione all'indietro |
| E86 | Lunghezza della LCS in O(min(n, m)) spazio | Θ(nm) tempo | `std::mem::swap` |

## Suggerimenti (solo se sei bloccato)

- **E83** Un nodo per casella, 6 archi uscenti (il dado), ma l'arrivo su una scala o un serpente ti sposta subito:
  l'arco va direttamente alla fine della scala/del serpente. Tutti gli archi costano 1.
- **E84** M(i, j) = A[i][j] + min(M(i-1, j), M(i, j-1)); la prima riga e la prima colonna hanno una sola strada.
- **E85** Nel caso di match prendi la diagonale, non il max delle tre: perché?
- **E86** Ogni riga usa solo la riga precedente e la stessa riga a sinistra.
