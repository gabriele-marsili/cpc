# Practice — L18 (25/11) — RMQ come mattoncino: colored range queries, salti tra inversioni

Esercizi per riscrivere da zero, in Rust, gli algoritmi della lezione. Le tracce sono in `src/lib.rs`
(una funzione per esercizio, con `todo!()` al posto del codice); i test confrontano il tuo codice con gli
esempi della lezione e con una forza bruta su input casuali.

```
cargo test -p practice_l18            # tutta la lezione
cargo test -p practice_l18 e75        # un esercizio
```

All'inizio i test falliscono (il `todo!()` va in panic): è normale. Quando passano, prova a dire a voce
complessità e correttezza; poi confronta con `soluzioni/lib.rs` (fuori dal crate, non viene compilato;
soluzioni scritte da Claude, non dal prof).

| # | Esercizio | Obiettivo | Rust che alleni |
|---|---|---|---|
| E74 | Array P delle occorrenze precedenti | Θ(n) atteso | `HashMap::insert` che restituisce il vecchio valore |
| E75 | `distinct(i, j)` con RMQ ricorsiva su P (albero cartesiano "al volo"), contando le chiamate | Θ(k) per query, 2k + 1 chiamate | sparse table, ricorsione, `i64` vs `usize` |
| E76 | Salti tra inversioni (CF 2031D), il problema lasciato aperto a lezione | Θ(n) | scansione da destra, massimi di prefisso |
| E77 | [extra, collega L12] contare i colori distinti di molte query offline con un Fenwick tree | Θ((n + q) log n) | `sort_by_key` su indici, Fenwick |

## Suggerimenti (solo se sei bloccato)

- **E74** Una sola passata con una mappa colore → ultima posizione vista.
- **E75** Perché 2k + 1: l'albero delle chiamate è binario pieno (ogni chiamata che riporta ne fa due),
  i nodi interni sono i k colori, le foglie sono interne + 1. Gli intervalli vuoti contano come chiamate.
- **E76** Prima trova un controesempio a "prendi l'elemento più piccolo più a destra e il massimo del prefisso fino
  a lì" (sulla lavagna basta l'1 in posizione 2). Poi: i gruppi (componenti del grafo delle inversioni) sono
  intervalli; tra i e i + 1 c'è un taglio sse max(a[0..=i]) <= min(a[i+1..]).
- **E77** Con le query ordinate per fine j, per ogni colore conta solo l'occorrenza più a destra in [0, j]:
  quando arrivi in p metti +1 in p e −1 in P[p]. È la stessa idea "prima/ultima occorrenza" di P, al contrario.
