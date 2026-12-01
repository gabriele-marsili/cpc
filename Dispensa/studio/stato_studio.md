> **Copia valida spostata nel vault (29/11/2026):** `~/Documents/ClaudeMemory/ClaudeMemory/Stato/Università/Tutor/Stato studio CPC.md`. Questo file resta come versione di partenza e non si aggiorna più.

# Stato dello studio — Competitive Programming and Contests (CPC)

File di stato per la skill di tutoraggio (Claude) e per NotebookLM. Lo stato più recente è il blocco "RIPRENDI DA:" in fondo:
a fine sessione sostituiscilo con quello prodotto da "salva stato".

## Configurazione del corso
- Corso: Competitive Programming and Contests, laurea magistrale AI, Unipi (prof. Rossano Venturini).
- Esame: orale online il 18/12/2026, su tutti gli argomenti (più i tre hands-on, già gestiti a parte).
- Fonti: `Dispensa/dispensa.pdf` (principale, sorgenti in `Dispensa/capitoli/`); PDF del prof `Lessons/Lx/*_2025.pdf`;
  appunti `Lessons/Lx/notes.md`; trascrizioni `Lessons/Lx/Lx_transcript.txt` (per controllare cosa ha detto il prof).
- Unità di studio: i 19 capitoli della dispensa.
- Abilità per unità: P problema e soluzione ovvia · I idea ed esecuzione a mano · C correttezza · K costo · R codice Rust.
  R la valuta solo Claude, perché servono i test.
- Esercizi: `Lessons/Lx/practice` (tracce con `todo!()` e test, `cargo test -p practice_lx`); soluzioni in `practice/soluzioni`, da non mostrare.
  `cargo` non c'è sul Mac: i test si eseguono nel cloud.
- Cancello: si passa all'unità successiva quando P, I, C, K sono almeno 4 e non ci sono errori aperti su quell'unità.
- Livelli: 0 mai visto · 1 sentito · 2 seguo · 3 con aiuto · 4 da solo · 5 so insegnarlo. "-" = non ancora diagnosticato.
- Lingua: italiano, termini tecnici in inglese; simulazioni d'orale anche in inglese.

## Piano (indicativo)
| Giorni | Cosa |
|---|---|
| 30/11 – 03/12 | Blocco 1: capitoli 1–6 (L1–L6) + verifica mista del blocco |
| 04/12 – 09/12 | Blocco 2: capitoli 7–12 (two pointers → applicazioni Fenwick) + verifica mista |
| 10/12 – 14/12 | Blocco 3: capitoli 13–19 (segment tree → RMQ) + verifica mista |
| 15/12 – 17/12 | Ripasso degli errori aperti, simulazioni d'orale complete |
Se un capitolo non passa il cancello, il piano scivola: meglio arrivare al 18/12 con tutto a 4 che con tutto visto a 2.

## RIPRENDI DA:
Data: 29/11/2026 — nessuna sessione ancora. Capitolo corrente: 1.

| Cap | Argomento | P | I | C | K | R |
|---|---|---|---|---|---|---|
| 1 | Leaders, Kadane, numero mancante | - | - | - | - | - |
| 2 | Sliding window maxima | - | - | - | - | - |
| 3 | Trapping rain water | - | - | - | - | - |
| 4 | Elemento duplicato, Floyd | - | - | - | - | - |
| 5 | Maggioranza, Misra–Gries | - | - | - | - | - |
| 6 | Binary search for the answer | - | - | - | - | - |
| 7 | Two pointers | - | - | - | - | - |
| 8 | Sweep line, closest pair | - | - | - | - | - |
| 9 | Frogs and Mosquitoes | - | - | - | - | - |
| 10 | Prefix sums | - | - | - | - | - |
| 11 | Fenwick tree | - | - | - | - | - |
| 12 | Applicazioni Fenwick | - | - | - | - | - |
| 13 | Segment tree | - | - | - | - | - |
| 14 | Strutture nei nodi, triplette | - | - | - | - | - |
| 15 | Lazy propagation | - | - | - | - | - |
| 16 | Segment tree persistente | - | - | - | - | - |
| 17 | Mo's algorithm | - | - | - | - | - |
| 18 | RMQ: sparse table, blocchi | - | - | - | - | - |
| 19 | RMQ O(1), albero cartesiano | - | - | - | - | - |

Registro errori (aperti):
(nessuno)

Ripassi da fare:
(nessuno)
