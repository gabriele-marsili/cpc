# Practice — L19 (30/11) — Programmazione dinamica: Fibonacci, conteggi, rod cutting, cammini su DAG

Esercizi per riscrivere da zero, in Rust, gli algoritmi della lezione. Le tracce sono in `src/lib.rs`
(una funzione per esercizio, con `todo!()` al posto del codice); i test confrontano il tuo codice con gli
esempi della lezione e con una forza bruta su input casuali.

```
cargo test -p practice_l19            # tutta la lezione
cargo test -p practice_l19 e81        # un esercizio
```

All'inizio i test falliscono (il `todo!()` va in panic): è normale. Quando passano, prova a dire a voce
la ricorrenza, i casi base e la complessità; poi confronta con `soluzioni/lib.rs` (fuori dal crate, non viene
compilato; soluzioni scritte da Claude, non dal prof).

| # | Esercizio | Obiettivo | Rust che alleni |
|---|---|---|---|
| E78 | Fibonacci modulo m con la potenza della matrice, iterativa sui bit di n | O(log n) | array `[[u64; 2]; 2]`, `u128` |
| E79 | Stringhe senza due zeri consecutivi; tassellazioni 2×n (stessa ricorrenza, casi base diversi) | O(n), O(1) spazio | tuple `(a, b) = (b, a + b)` |
| E80 | Rod cutting bottom-up con la ricostruzione dei tagli | Θ(n²) | due cicli annidati, array delle "frecce" |
| E81 | **Compito del prof**: rod cutting come cammino più lungo su un DAG | Θ(\|V\| + \|E\|) | liste di adiacenza `Vec<Vec<(usize, i64)>>` |
| E82 | **Compito del prof**: Facebook Robber (mai due case adiacenti) | Θ(n), O(1) spazio | `iter`, `max` |

## Suggerimenti (solo se sei bloccato)

- **E78** Tieni `res = I` e `a = A`; per ogni bit di n: se è 1, `res = res·a`; poi `a = a·a`.
- **E79** Guarda l'ultimo bit / l'ultima colonna. Con lo 0 in fondo, che cosa deve esserci per forza prima?
  Controlla i casi base sui primi valori (n = 1, 2, 3) prima di fidarti della ricorrenza.
- **E80** Salva per ogni i la lunghezza dell'ultimo pezzo che ha dato il massimo, poi segui le frecce da n.
- **E81** Che cosa rappresenta un nodo? Pensa a "quanta parte della sbarra ho già sistemato". Che cosa rappresenta un arco?
- **E82** Ricorrenza: la casa i la prendi o no? Sul DAG: dalla casa i a quali case j puoi andare dopo, e quali
  archi puoi togliere senza guardarli perché non stanno mai su un cammino ottimo?
