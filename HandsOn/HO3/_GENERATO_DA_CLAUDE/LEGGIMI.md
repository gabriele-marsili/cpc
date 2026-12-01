# Hands-On 3 — cosa c'è qui (GENERATO DA CLAUDE)

Questa cartella contiene solo materiale generato da Claude. Non fa parte della consegna.
La tua revisione va in `../revisione.md`, scritta da te.

## Consegna (messaggio del prof su Telegram, 30/11/2026)
Ognuno rivede un set di note del corso. Due parti:
1. **Punti poco chiari**: dove ti sei bloccato, dove manca un passaggio, dove un esempio o una figura non aiuta, dove la notazione
   confonde o qualcosa è sbagliato. Cita la frase o la sezione, di' cosa non è chiaro e, se puoi, come sistemarlo.
2. **Altri problemi**: problemi (Codeforces, LeetCode, …) risolvibili con la tecnica delle note, con link e una breve spiegazione
   di come si applica.
Scadenza **10/01/2027**. Il prof ringrazierà ognuno per nome nelle note revisionate.
Note assegnate: **Applications of Binary Search** (https://pages.di.unipi.it/rossano/blog/2023/binarysearch/).
Formato della consegna: non specificato nel messaggio. Ipotesi (come HO1 e HO2): PDF via email, report in LaTeX in `../report/`
(es. `Handson_3_Gabriele_Marsili.tex`). Da confermare con il prof prima di consegnare.

## Copia delle note
`note_binarysearch_2026-11-30.html` (pagina salvata il 30/11/2026) e `.txt` (testo con righe numerate, comodo per citare).
Se il prof aggiorna la pagina, confronta con questa copia prima di citare.

## Piano proposto
- **Ora, insieme al capitolo 6 della dispensa** (blocco 1 del piano di studio, fino al 3/12): leggi le note del prof come fonte
  principale per la binary search e annota subito in `revisione.md` ogni punto in cui ti blocchi. Esegui il codice delle note
  (copialo in un crate e scrivi tu i test): i punti più utili per il prof sono quelli verificati con un esempio o un controesempio.
  Tempo: 30-45 minuti al giorno, non di più. L'orale del 18/12 viene prima.
- **Dopo il 18/12**: la parte dei problemi. Cercane 5-8, risolvine davvero almeno i principali, e per ognuno scrivi predicato,
  perché è monotono, intervallo di ricerca e costo (la ricetta del capitolo 6). Poi rileggi tutto e chiedi al prof il formato.

## Come ti aiuta Claude (regole come per HO1 e HO2)
- Fa domande sulle note e sui tuoi punti (tutor), verifica con codice e test le affermazioni che trovi, controlla le tue soluzioni
  dei problemi con i test.
- Non scrive il testo della revisione né le spiegazioni dei problemi, e non ti dà i punti deboli già pronti.
- Correzione (30/11): nella dispensa Claude aveva segnalato un errore nel codice di `select_intervals` (limite della ricerca).
  Nella versione attuale delle note non c'è: il codice usa `span`. Il capitolo 6 della dispensa è stato corretto.
