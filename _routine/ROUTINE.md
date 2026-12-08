# Routine CPC — aggiornamento appunti delle lezioni

Corso: Competitive Programming and Contests (magistrale AI, Unipi, prof. Rossano Venturini), a.a. 2026/27.
Lezioni: lunedì 11-13, mercoledì 14-16. Lingua delle lezioni: inglese. Appunti prodotti: in inglese (come L2/L3).
Pagina del corso: https://pages.di.unipi.it/rossano/competitive/ (leggila con WebFetch: curl è bloccato dal proxy,
sia nel cloud sia sul Mac). Contiene l'elenco lezioni con i link alle note del prof (blog) e agli esercizi.

Esempio completo di lezione già sistemata: `Lessons/L3/` (L3.tex/L3.pdf, board/, figs/, src/, claude_notes.md,
L3_transcript.txt). Usa `Lessons/L3/L3.tex` come modello: stesso preambolo, stessi comandi `\board`, `\extra`,
stesse box. È lo standard da mantenere.

## Dove stanno le cose
- Mac, shell `device_bash`: `$HOME/mnt/CPC` (cartella del corso) e `$HOME/mnt/Downloads`.
  Per device_stage_files / device_commit_files i percorsi sono
  `/Users/piccoletto/Desktop/Everything/pisa/corsi/magistrale/secondo_anno/CPC/...` e `/Users/piccoletto/Downloads/...`.
- La shell del Mac ha ffmpeg e python3 ma NON cargo, e ha solo 3 GB di RAM: trascrizione, LaTeX e `cargo test` si fanno nel cloud.
- Scratch sul Mac: `CPC/_routine/tmp/` (ignorata da git). Mai scratch in Lessons/ o in Download.

## Regole
1. Non modificare mai i file scritti da Octech: `notes.md` di ogni lezione, il suo codice (es. `Lessons/L4/src/lib.rs`,
   `naive_sol.py`, ...). Sono FONTI: leggili, spesso contengono cose dette a lezione o sue soluzioni.
   Se una lezione ha già un `src/lib.rs` suo, il tuo codice va in `src/claude.rs` e in `lib.rs` aggiungi solo la riga
   `pub mod claude;` in fondo (unica modifica ammessa ai suoi file).
2. File generati dalla routine (tex/pdf/claude_notes.md/board/figs/transcript, e il codice in claude.rs o nei lib.rs creati da te):
   se `check_new.py` li segnala in `generated_edited_by_user`, Octech li ha modificati a mano: NON sovrascriverli,
   scrivi la nuova versione accanto con suffisso `_new` e dillo nel messaggio finale.
3. Distingui sempre cosa viene dalla lezione e cosa no: tutto ciò che non è stato detto/scritto dal prof va marcato `\extra{}`.
   Il codice del prof (dalle sue note sul blog) va copiato identico, con solo commenti aggiunti, e attribuito.
   Non inventare contenuti: se un punto della trascrizione non è chiaro, dillo nel PDF ("unclear in the recording").
4. Niente git commit, niente push.
5. Lo stato (`check_new.py --segna`) si aggiorna SOLO a lavoro finito e verificato. Se qualcosa fallisce a metà,
   non segnare: la prossima esecuzione riprende.

## Procedura
1. `python3 $HOME/mnt/CPC/_routine/check_new.py` → JSON con `new`, `changed`, `generated_edited_by_user`.
   Se `new` e `changed` sono vuoti: fine, messaggio "Nessun materiale nuovo per CPC".
2. Raggruppa per lezione (campo `lesson`; per i file senza numero deducilo dalla data e dall'elenco lezioni del corso:
   L1 16/09, L2 21/09, L3 23/09, L4 28/09, L5 30/09, poi lun/mer). Una lezione alla volta, in ordine.
3. Registrazioni in Download (es. `L_05.MP4`): spostale in `Lessons/L<n>/` — `cp -n`, confronta `sha1sum`, poi `rm`
   dell'originale. Se `rm` dà "Operation not permitted", chiedi il permesso di eliminare in Download
   (device_request_delete_permission); se non arriva, lascia l'originale e dillo nel messaggio finale.
   Crea `Lessons/L<n>/` se manca. Aggiungi `*.mp4`-simili a .gitignore se non già coperti.
4. Se c'è una registrazione nuova:
   a. sul Mac, in `_routine/tmp/L<n>/`:
      `ffmpeg -v error -y -i REC -vn -ac 1 -ar 16000 -c:a libopus -b:a 24k audio.ogg`
      `mkdir frames && ffmpeg -v error -y -skip_frame nokey -i REC -vf "fps=1/20,scale=1366:-1" -q:v 5 frames/f_%04d.jpg`
      `tar cf frames.tar frames` (ogni comando < 180 s; per video > 2h dividi con -ss/-t).
   b. device_stage_files di audio.ogg e frames.tar → nel cloud.
   c. nel cloud: setup e `transcribe.py` come descritto nel file stesso (copialo dal Mac leggendolo con device_bash `cat`).
      Mentre gira, `sheets.py frames/ sheets/` e guarda TUTTI i fogli con Read: sono le pagine scritte a mano del prof.
   d. leggi TUTTA la trascrizione (non a campione). Termini storpiati tipici: "DAC/deck"=deque, "hip/ape"=heap,
      "B3"=BTree, "Rossano's notes" = blog del prof.
   e. scegli 5-10 frame significativi (algoritmi, dimostrazioni, esempi, figure) e ritagliali in `board/*.jpg`
      (ritaglia via la barra degli strumenti in alto, ~primi 110 px a 1366 di larghezza; controlla ogni ritaglio a occhio).
5. Se NON c'è registrazione ma ci sono note/codice di Octech: prepara comunque una versione provvisoria dagli appunti di
   Octech + pagina del corso + note del prof, con in testa una box rossa "Provvisorio: registrazione non ancora disponibile".
   Quando arriva la registrazione, la lezione va rifatta sulla trascrizione.
6. Scrivi `Lessons/L<n>/L<n>.tex` sul modello di L3: box fonti in testa, indice, sezioni nell'ordine della lezione,
   immagini `\board`, figure tue (matplotlib, script `figs/make_figs.py`, output PDF vettoriale) marcate `\extra`,
   compiti/esercizi assegnati dal prof ben visibili, "cosa viene la prossima volta" se detto.
   Compila con `xelatex` due volte nel cloud, niente errori; guarda le pagine renderizzate (pdftoppm) prima di consegnare.
   Poi `claude_notes.md` = versione markdown del PDF (pandoc da una copia del tex senza preambolo, come fatto per L3)
   e `L<n>_transcript.txt` con una riga d'intestazione che dice che è automatica e non rivista.
7. Codice: crate `Lessons/L<n>` (Cargo.toml con `version.workspace = true`, `edition.workspace = true`) aggiunto ai
   `members` del Cargo.toml radice. Dentro: codice del prof dalle note (se c'è), implementazioni degli algoritmi visti,
   test (esempi della lezione + confronto con forza bruta su input casuali), eventuali binari in `src/bin/`.
   Se Octech ha scritto una sua soluzione, NON toccarla: aggiungi test in claude.rs che la confrontano con la forza bruta
   e riporta nel messaggio finale se trovi un bug (con l'input che lo mostra).
   `cargo test -p l<n>` nel cloud (copia lì il workspace minimo: Cargo.toml radice + le lezioni necessarie). Deve passare.
8. Riporta i file sul Mac con device_commit_files (da /mnt/user-data/outputs/...), poi dal Mac:
   `cd $HOME/mnt/CPC && python3 _routine/check_new.py --segna-generati <file generati>` e infine
   `python3 _routine/check_new.py --segna`. Pulisci `_routine/tmp/L<n>/` (se rm non è permesso, lascia: è ignorata da git).
9. Messaggio finale, in italiano e breve: lezioni sistemate (e se provvisorie), compiti assegnati dal prof, bug trovati nel
   codice di Octech, file lasciati accanto con `_new`, cosa non è stato possibile fare.

## Aggiunte (01/10/2026)
- Trascrizione Teams: se nella cartella della lezione c'è un `.docx` tipo `L_04-en-US.docx` (trascrizione automatica di Teams),
  usalo come trascrizione (estrai il testo da word/document.xml) e salta la trascrizione con sherpa-onnx; servono comunque i frame.
- Note del prof in PDF (esportate dal suo iPad): `Lessons/L3/SlidingWindowMaxima.pdf` (TRW + SWM, 2026) e `Lessons/L5/Pearls_2025.pdf`
  (note dell'ANNO SCORSO sulle "pearls": 100 prigionieri, duplicato, Floyd, majority/Boyer-Moore, Misra-Gries, scacchiera/domino).
  Se arrivano nuovi PDF del prof, spostali (mv, nomi senza spazi) nella lezione a cui si riferiscono e includine le pagine nel tex
  con `\includegraphics[page=N,trim=...,clip]` (vedi i comandi `\profpage`/`\oldnotes` in L3.tex/L4.tex), al posto dei frame del video
  quando coprono lo stesso contenuto. Le note 2025 vanno sempre marcate come "last year" ed `\extra` se non viste a lezione.
- L4 è finita con un compito (sistemare il bug della soluzione "destroy A"): controlla in L5 come l'ha risolto il prof.
- Todoist: per ogni lezione sistemata (non provvisoria) aggiungi un'attività nel progetto "📚 Studio esami", sezione
  "Competitive Programming and Contests" (sectionId 6hg5Fq9xJpmgFX43), etichetta `cpc`, sul modello di "[CPC L4] ...":
  titolo "[CPC L<n>] <argomenti>", descrizione con durata stimata · pagine · data lezione, riga "Apri: file:///Users/piccoletto/Desktop/Everything/pisa/corsi/magistrale/secondo_anno/CPC/Lessons/L<n>/L<n>.pdf",
  riga "Codice: ..." e riga "Fatto quando: ...". Compiti assegnati dal prof: attività separata "[CPC L<n> compito] ..." con priorità p2.
  Prima controlla con find-tasks che l'attività non esista già (non creare doppioni).
- L5 (30/09) PROVVISORIA è la "Part II" di `Lessons/L4/L4.pdf` (Octech vuole L4 e L5 insieme nella cartella L4, con chiaro
  dove si è fermato il prof). Quando arrivano registrazione/trascrizione di L5: scrivi L5 per bene in `Lessons/L5/`
  (PDF, codice, test) e in L4.tex sostituisci la Part II con un rimando breve a `Lessons/L5/L5.pdf`, aggiornando la box "Where we are".
- Esercizi: `CPC/Esercizi/` è un crate di esercizi per Octech (tracce con `todo!()` in src/lN.rs, test, soluzioni in
  `Esercizi/soluzioni/` fuori dal crate, README con elenco e suggerimenti). Per ogni lezione nuova sistemata (non provvisoria)
  aggiungi `src/l<n>.rs` con 2-5 esercizi sugli algoritmi della lezione (traccia, obiettivo di complessità, cosa si allena in Rust,
  test con esempi della lezione + confronto con forza bruta), la soluzione in `soluzioni/l<n>.rs`, la riga `pub mod l<n>;` in lib.rs
  e le righe in README. Verifica nel cloud che i test passino con le soluzioni copiate al posto delle tracce e che le tracce compilino.
  Non toccare mai i file src/lN.rs già esistenti: potrebbero contenere le soluzioni di Octech. Quando L5 sarà rifatta sulla
  registrazione, se gli esercizi E19-E22 non corrispondono alla lezione vera, aggiungine di nuovi invece di modificarli.
- (04/10) Octech ha rinominato `Lessons/L4` in `Lessons/L4_and_L5` e il PDF in `L4_and:L5.pdf` (nel Finder appare come "L4_and/L5.pdf"),
  e ha aggiunto i suoi appunti `notes_L5.md` (fonte, non toccarli). Se ricompili L4.tex, rinomina l'output come il suo PDF;
  in generale rispetta nomi e cartelle che sceglie lui e aggiorna di conseguenza i `members` del Cargo.toml radice.

## Struttura aggiornata (04/10/2026) — vale più delle note precedenti dove sono in conflitto
- Una cartella per lezione `Lessons/L<n>/` con: `L<n>.tex/.pdf`, `claude_notes.md`, `board/`, `figs/`, il crate della lezione
  (`Cargo.toml` + `src/`, nome `l<n>`), le note e il codice di Octech, e la sottocartella **`practice/`** con gli esercizi.
- L4 e L5 sono di nuovo separate: `Lessons/L4` (L4 vera) e `Lessons/L5` (L5 PROVVISORIA dalle note 2025; `Pearls_2025.pdf` è in L5;
  `Lessons/L5/notes.md` sono gli appunti di Octech su L5, ex notes_L5.md). Quando arriva la registrazione di L5, rifai `Lessons/L5`
  sulla registrazione (togli "provisional"), e aggiorna il rimando in fondo a L4.tex se serve.
- Esercizi: NON c'è più `CPC/Esercizi`. Per ogni lezione `Lessons/L<n>/practice/` è un crate `practice_l<n>`:
  `src/lib.rs` (tracce con `todo!()` + test), `src/util.rs` (Rng), `soluzioni/lib.rs` (fuori dal crate), `README.md` (tabella + suggerimenti).
  Per una lezione nuova crea `practice/` così (2-5 esercizi), aggiungi `"Lessons/L<n>/practice"` e `"Lessons/L<n>"` ai members del
  Cargo.toml radice, verifica nel cloud che le soluzioni passino i test e che le tracce compilino senza warning.
  Non sovrascrivere mai un `practice/src/lib.rs` esistente: può contenere le soluzioni di Octech.

## Stato al 05/10/2026
- L5 è stata rifatta sulla registrazione (non è più provvisoria). Il prof è arrivato fino a Boyer-Moore (inserimenti sì,
  cancellazioni annunciate per L6).
- L6 (lunedì 05/10) NON è ancora integrata: in `Lessons/L6/` ci sono già `notes.md` di Octech (sezione [L5] ripasso + [L6]),
  `Binary_search_2025.pdf` (note 2025 del prof: puzzle scacchiera/Alice&Bob, binary search for the answer, exponential search,
  two pointers, sweep line, closest pair, frogs and mosquitoes), e un codice/practice PROVVISORI su maggioranza con
  cancellazioni e Misra-Gries (`src/lib.rs`, `practice/` E22-E23, dalle note 2025). Quando arriva la registrazione di L6:
  scrivi L6.tex/pdf sulla registrazione partendo da dove finisce L5, includi le pagine di `Pearls_2025.pdf` (in Lessons/L5) e di
  `Binary_search_2025.pdf` per ciò che è stato fatto, sistema `src/lib.rs` (generato da te) e AGGIUNGI esercizi in practice
  (non toccare E22-E23 se Octech li ha modificati: controlla generated_edited_by_user / confronta con soluzioni).
- Gli esercizi ora sono numerati: L5 = E19-E21, L6 = E22-E23 (+ nuovi da E24).
- (05/10) Creato `Lessons/L6/L6.pdf` PROVVISORIO (da notes.md di Octech + Pearls_2025 p.14-17): maggioranza con
  inserimenti/cancellazioni (contatori per bit), Misra-Gries, puzzle scacchiera. Quando arriva la registrazione di L6,
  rifallo sulla registrazione mantenendo questo inizio e aggiungendo ciò che segue (probabilmente Binary_search_2025.pdf).
- (05/10) L6.pdf provvisorio ora include anche puzzle (scacchiera, Alice & Bob) e binary search (Binary_search_2025.pdf p.1-4 +
  blog del prof): ricerca binaria, binary search for the answer (sqrt, social distancing), exponential search, problema
  dell'auto/carburante (solo enunciato). practice L6 = E22-E27. Trovato un bug nel codice del blog (select_intervals: limite
  superiore l = numero di punti invece dell'ampiezza), corretto in L6/src/lib.rs. Le pagine 5-13 (two pointers, sweep line,
  closest pair, frogs) NON sono in L6: vanno nella lezione in cui il prof le fa.
- (05/10, 13:30) L6 provvisorio riallineato agli appunti presi da Octech DURANTE la lezione (notes.md 12:57): fatti a lezione, in ordine,
  maggioranza con cancellazioni → Misra-Gries → scacchiera → auto/carburante (enunciato completo: rifornimento f_i in ogni punto) →
  binary search for the answer → social distancing (le note si fermano qui). Alice & Bob, codice binary search/sqrt, exponential search
  NON sono nelle note: marcati "[not in your notes]". Aggiunti l6::min_initial_fuel (BS) e min_initial_fuel_linear [extra] con test.
  Ancora nessuna registrazione L6 in Download.
- (09/10) Creato `Lessons/L7/` PROVVISORIO (registrazione non ancora uscita): dalla pagina del corso (07/10 = "Two pointers
  trick and BST", obbligatori Longest k-Good Segment e Frogs and Mosquitoes) + Binary_search_2025.pdf p.5 e p.10-13.
  Codice l7 + practice E28-E30. Quando arriva la registrazione di L7, rifallo su quella. La pagina del corso indica L8 (12/10)
  = Sweep Line (blog 2023/sweepline, note p.6-9: max overlapping intervals, closest pair of points).
- Il problema dell'auto/carburante in L6 è chiarito dalle note di Octech (L6/notes.md): a ogni punto si rifornisce di f_i litri,
  G* = carburante minimo iniziale; da integrare quando L6 viene rifatta sulla registrazione.
- (09/10) Evidenziazione nei PDF (richiesta di Octech, provata su L7.pdf): legenda in testa e quattro colori con il pacchetto
  `soul` -> \hly{} giallo = generale/da ricordare, \hlg{} verde = cose buone (funziona, efficiente, corretto),
  \hlp{} viola = cose cattive (errori, trappole, costi), \hlb{} blu = definizioni e risultati chiave. Macro e legenda:
  copia il preambolo e la riga "Highlights" da Lessons/L7/L7.tex. Dentro \hl* la matematica va in \mbox{$...$}.
  Nel cloud soul.sty non c'è: curl -sLo /tmp/soul.zip https://mirrors.ctan.org/macros/generic/soul.zip, unzip,
  `latex soul.ins`, copia i .sty in ~/texmf/tex/latex/soul/. Usala per le lezioni nuove (frasi brevi, senza esagerare).
- (12/10) L7 rifatta sulla registrazione (Lessons/L7/L_07.MP4, trascrizione L7_transcript.txt). Contenuto REALE del 07/10:
  fine binary search for the answer (social distancing O((n+c) log l), d* <= l/c; auto/carburante con BS) -> puzzle scacchiera
  mutilata (parità) + follow-up aperto "togli 1 nera e 1 bianca: tiling sempre possibile? algoritmo?" (soluzione in L8) ->
  two pointers (longest k-good, palindromo, alternativa BS for the answer Θ(n log n); l'esempio del prof dà 5 ma la risposta
  giusta è 6) -> SWEEP LINE: max intervalli sovrapposti (contatori -> eventi ordinati Θ(n log n) -> parentesi bilanciate).
  Frogs and Mosquitoes NON spiegato: resta come appendice "preview" in L7.pdf (e E30). Il prof annuncia per L8: closest pair
  of points (sweep line) + "un problema con molti BST" (probabilmente Frogs). In L8 quindi NON rifare max overlapping intervals:
  parti da closest pair, e se fa Frogs integra/sposta l'appendice di L7 in L8. practice L7 = E28-E34.
- (12/10) Hands-On 1 uscito: scaffold in CPC/HandsOn/HO1 (crate handson1, membro del workspace) con SOLO il codice del prof.
  Octech lo risolve A MANO; la correzione con Claude solo quando lo chiede. NON scrivere soluzioni/suggerimenti, NON toccare
  HandsOn/ nelle routine (solo segnalare se cambia), NON pubblicarlo (pubblica.json): condividere codice è vietato.
- (12/10) Su richiesta di Octech: L7/notes.md (sue note) riordinate e integrate con tutta la lezione 07/10; la parte su
  Frogs and Mosquitoes spostata in Lessons/L8/notes.md (creata, solo notes.md per ora). Backup dell'originale in
  _routine/tmp/L7/notes_backup_2026-10-12.md. Quando arriva L8: crea L8.tex/pdf, sposta l'appendice Frogs da L7.pdf
  (e frogs_and_mosquitoes / E30 da L7 se Octech lo vuole) e integra L8/notes.md.
- (12/10) L8 fatta dalla registrazione (Lessons/L8/L_08.MP4): soluzione puzzle tiling (catena/ciclo, Gomory), puzzle Alice & Bob
  (pari/dispari, albero di gioco -> DP), closest pair of points (sweep line per x + BST per y con cancellazione dei punti a
  sinistra della striscia). Crate l8 + practice E35-E38 (workspace aggiornato). Frogs and Mosquitoes ANCORA non spiegato
  ("siamo 1 ora indietro"): resta in L7 (appendice, E30) e in fondo a L8/notes.md; quando lo fa, mettilo nella lezione giusta.
  L8/notes.md (di Octech) integrato su richiesta; backup in _routine/tmp/L8/notes_backup_2026-10-12.md.
- (12/10) Su richiesta di Octech: Frogs and Mosquitoes spostato in Lessons/L9 (PROVVISORIA): L9.tex/pdf (dalle note 2025),
  crate l9 (frogs_and_mosquitoes + test), practice_l9 E39 (ex E30, tolto da L7), notes.md (la sua sezione, tolta da L8/notes.md).
  L7.pdf senza più appendice. Quando arriva la registrazione L9: rifai L9 sulla registrazione (Frogs se lo fa, più il resto).
  Download: cancellato L_08.MP4 (copia in Lessons/L8). L_07.MP4 NON cancellato: Lessons/L7/L_07.MP4 non esiste più (rimosso da
  Octech), quindi quella in Download è l'unica copia -> chiedere prima di cancellarla.
- (17/10) Hands-On 1: Octech l'ha risolto a mano (src/lib.rs, corretto: verificato con brute force). Su sua richiesta, bozza di
  chiusura in HandsOn/HO1/draft/ (lib.rs rifinito, report Handson_1_solution_YOUR_NAME.tex/pdf, EMAIL.txt, README_DRAFT.md).
  src/lib.rs NON toccato: decide lui cosa copiare. Ancora da fare (lui): nome/matricola, scadenza, invio.
- (19/10) Octech: il codice e il report dell'Hands-On devono essere SUOI. HandsOn/HO1/src/lib.rs = sua versione (non toccarla).
  Tutto ciò che è generato sta in HandsOn/HO1/_GENERATO_DA_CLAUDE/ (file con suffisso _GENERATO; LEGGIMI.md spiega). Al massimo
  test generati (test_aggiuntivi_GENERATI.rs, sulla sua API), che decide lui se incollare. Mai scrivere soluzioni/report in src/.
- (19/10) L9 rifatta sulla registrazione (Lessons/L9/L09.MP4, spostata lì da Octech; trascrizione L9_transcript.txt).
  Contenuto REALE del 14/10: Frogs and Mosquitoes spiegato per intero (dynamic 1D point location, predecessore, issue #1-#3,
  Θ((n+m) log(n+m))), poi prefix sums STATICHE (checklist "quante query distinte?", P in Θ(n), A scartabile) e
  Ilya and Queries (CF 313B, online vs offline). Crate l9 + modulo prefix_sums (codice del blog), practice E39-E42.
  In Lessons/L9 ci sono anche due PDF estranei al corso (Robinhood_in_Octech_2026-09-26.pdf, StonkFun_in_breve.pdf): non toccati.
- (19/10) L10 (lunedì 19/10) PROVVISORIA dalle note di Octech + blog prefixsums/fenwick: Little Girl and Maximum Sum,
  Number of Ways (il "problem #2" non è nelle note), Fenwick tree (costruzione; le note si fermano ai tempi di sum/add).
  Crate l10 (little_girl, number_of_ways, fenwick::FenwickTree, codice del prof + test), aggiunto ai members. Niente practice
  finché è provvisoria. Bug nel codice del blog: number_of_ways panica con n = 1 (a.len() - 2). Quando arriva la
  registrazione di L10 (o la .docx Teams): rifarla sulla registrazione e aggiungere practice L10 (da E43).
- (21/10) L10 rifatta sulla registrazione (Lessons/L10/L_10.MP4, 85 min, trascrizione L10_transcript.txt). Contenuto REALE del 19/10:
  Little Girl ("problem #2": il #1 era Ilya in L9) con frequenze via sweep line Θ(m log m) e via array B (+1/-1) Θ(n+m),
  counting sort C_b/C_e ≡ B, lezione "considera la grandezza dei valori"; Number of Ways ("problem #3", lineare: + blu / punti rossi,
  suffix sum sugli indicatori); Fenwick tree: motivazioni, soluzioni banali, versione rilassata (somme solo a potenze di 2), radice finta.
  LA REGISTRAZIONE SI FERMA A 84:54 (iPad scarico): il resto del Fenwick (sottoproblemi, figli = zeri finali, sum/add) è solo dalle note
  di Octech -> in L11 controllare se il prof riprende e integrare. practice L10 = E43-E46 (workspace aggiornato).
  PDF del prof aggiunti da Octech il 21/10: Prefix_sums_2025.pdf -> Lessons/L10 (p.1-2 = L9, p.3-7 = L10);
  Segment_tree_2025.pdf -> Lessons/L11 (non ancora fatto a lezione: usarlo per L11+); SlidingWindowMaxima.pdf era un doppione
  identico di Lessons/L3/SlidingWindowMaxima.pdf -> spostato in _routine/tmp/_to_delete/ (cancellazione non permessa).
- (21/10, 16:30) L11 (mercoledì 21/10) PROVVISORIA, registrazione non ancora uscita: da L11/notes.md di Octech (presi a lezione) +
  blog fenwick + pagina del corso (21/10 = "Applications of Fenwick tree and Range update with Fenwick tree"; obbligatorio Nested Segments CF 652D,
  opzionale Pashmak 459D). Le note coprono: livelli, Sum (parent = i - (i&-i)), Add (right sibling, Θ(log n)), counting inversions fino
  alla variante mergesort (le note si fermano lì). Marcati "[not in your notes]": inversioni con BIT, Nested Segments, UpdateArray, RangeUpdate
  (codice del blog). Le note L11 confermano la ricostruzione della fine di L10 (L10.pdf §3.4). Crate l11 (fenwick, inversions, nested, range),
  aggiunto ai members. Niente practice finché è provvisoria. Quando arriva la registrazione di L11: rifarla e aggiungere practice L11 (da E47).
  Download: L_10.MP4 e i tre PDF (Prefix sums 2025, Segment tree 2025, SlidingWindowMaxima) sono doppioni identici di file già in Lessons/,
  NON cancellati (cancellazione negata in automatico): chiedere a Octech.
- (27/10) L11 rifatta sulla registrazione (Lessons/L11/L_11.MP4, 91 min, trascrizione L11_transcript.txt). Contenuto REALE del 21/10:
  ripasso Fenwick (versione rilassata, ricorsione, radice finta), livelli = numero di bit a 1, altezza log n, Sum e parent i-(i&-i)
  (trucco tabella a byte, trailing zeros, complemento a 2), Add con i fratelli destri i+(i&-i), complessità log^2 n (lasca) -> log n
  e discussione sull'albero sbilanciato a destra, poi counting inversions: definizione, insertion/bubble/"stupid" sort, variante mergesort.
  LA LEZIONE FINISCE A 90:44 con "can we get the same running time using Fenwick tree?": la soluzione con BIT NON è stata data.
  Le note di Octech coincidono con la registrazione. practice L11 = E47-E49 (workspace aggiornato). Crate l11 ridotto (fenwick, inversions
  mergesort/insertion); nested.rs e range.rs spostati (mv) in Lessons/L12/src.
  PDF del prof aggiunto da Octech il 27/10: FenwickTree_2025.pdf -> Lessons/L11 (p.1-6 = L10/L11, p.7-15 = L12: inversioni con BIT + remap,
  Nested Segments (versione BIT sugli estremi sinistri), Update the Array, range update con due BIT). Download ripulito (L_11.MP4 e PDF
  cancellati dopo sha1, permesso concesso).
- (27/10) L12 (lunedì 26/10) PROVVISORIA E RICOSTRUITA: nessuna registrazione, nessuna nota di Octech, niente sulla pagina del corso per il 26/10.
  Contenuto ipotizzato = FenwickTree_2025.pdf p.7-15 + blog fenwick (proseguimento naturale di dove si ferma L11). Crate l12 (fenwick,
  inversions BIT + remap, nested blog + versione 2025, range UpdateArray/RangeUpdate), membro del workspace. Niente practice finché
  provvisoria. Quando arrivano registrazione o notes.md di L12: rifarla (se il prof ha già iniziato i segment tree: Segment_tree_2025.pdf in L11),
  e aggiungere practice L12 (da E50).
- (28/10) L12 rifatta sulla registrazione (Lessons/L12/L_12.MP4, 91 min; Download ripulito). Contenuto REALE del 26/10: inversioni con
  Fenwick tree (array F delle frequenze, Θ(max(A) + n log max(A))), remapping (hash map in ordine di apparizione = SBAGLIATO; ordinare + rango;
  hash map vs sort -> benchmark; remap+BIT non batte il mergesort né con valori illimitati né con max in O(n^c)/radix sort), poi Nested Segments
  ricavato con gli studenti: idee fallite (due BIT start/end, inizi etichettati con le fini), soluzione del prof = UN BIT sugli inizi, segmenti
  per fine DECRESCENTE, RangeSum(l,r)-1 e poi togli il proprio 1 (l12::nested::nested_segments_2026); varianti online (difficile) / query offline.
  Il prof va più lento di proposito: "serve un'altra lezione" -> Update the Array e range update NON fatti: restano come APPENDICE "preview" in
  L12.pdf (e l12::range). Quando li fa (probabilmente L13 del 28/10): spostali nella lezione giusta. practice L12 = E50-E52.
  Lessons/L13 esiste già (vuota, creata da Octech).
- (29/10) REGOLA ESERCIZI (richiesta di Octech): nella sezione "Exercises" di ogni lezione Lx scrivi PRIMA cosa assegna la pagina del corso
  PER QUELLA DATA (se la riga non c'è: "nessuna riga per quella data, niente di nuovo"), poi a parte "ancora aperti da righe precedenti del 2026"
  indicando la data della riga (es. "mandatory nella riga del 21/10/2026"). Mai etichettare un titolo di sezione o un problema come "mandatory"
  senza la data della riga. Le righe della pagina sono il piano del prof, non ciò che è stato fatto in aula (quest'anno è più lento).
  Mai usare la sezione "Last Year Lectures" per gli esercizi: le note 2025 servono solo come contenuto, sempre marcate "last year".
- (29/10) L13 (mercoledì 28/10) fatta dalla registrazione (Lessons/L13/L_13.MP4, 97 min, messa lì da Octech; doppione in Download cancellato).
  Contenuto: Update the Array (V con A[i] = prefix sum di V, +v/-v) -> range update + Sum (riduzione Access <= Sum; caso "tutti i range da 1":
  Sum(i) = i*FT1.Access(i); correzione con array Err: +v(i-1) dentro, -v(j-i+1) dopo; Sum = i*FT1.Access - Err.Access) -> digressione ETH/OpenAI
  (verificata sulla stampa: è ETH, Williams/Impagliazzo/Paturi organizzano la verifica, non coautori) -> SEGMENT TREE intro (build bottom-up Θ(n),
  Add Θ(log n), RangeSum top-down a tre casi). COMPITO A VOCE: "il RangeSum top-down è lineare o meglio?" (risposta in Segment_tree_2025.pdf
  p.3-4: NON scriverla negli appunti finché il prof non la dà; in L13.pdf solo un suggerimento).
  Spostati: l12::range -> l13::range (+ RangeUpdateLecture), Segment_tree_2025.pdf da L11 a L13. Appendice "preview" tolta da L12.pdf.
  Crate l13 (fenwick, range, segment_tree) + practice E53-E55. La pagina del corso non ha righe per 26/10 e 28/10 (ultima riga 21/10).
- (04/11) L14 (lunedì 02/11) PROVVISORIA, registrazione non ancora uscita (in Download solo IMG_88xx.MOV del 02-03/11: video brevi del telefono,
  non lezioni, non toccati). Da L14/notes.md di Octech + Segment_tree_2025.pdf p.3-9 (in Lessons/L13): risposta alla domanda di L13 (RangeSum
  visita O(log n) nodi), RMQ dinamico (argmin), RMQ con occorrenze (min, count), Search(s) su valori non negativi (Θ(log n) vs BS Θ(log² n)),
  #occs (le note si fermano all'enunciato; soluzione hash map per nodo dalle note 2025, marcata "[not in your notes]"). Crate l14 (range_sum,
  rmq, rmq_occ, search, occs) aggiunto ai members; niente practice finché provvisoria. Pagina del corso: ancora nessuna riga dopo il 21/10,
  niente Hands-On 2 nel 2026. Quando arriva la registrazione di L14: rifarla e aggiungere practice L14 (da E56). Note 2025 p.10-19 (Successor,
  fractional cascading, triplette, lazy propagation, persistent) non ancora fatte a lezione. L15 (04/11): nessun materiale al momento.
- (06/11) Hands-On 2 uscito (https://pages.di.unipi.it/rossano/blog/2024/handson2/, Segment Tree: Min and Max + Is There).
  Scaffold in HandsOn/HO2 (crate handson2, aggiunto ai members): src/main.rs e src/lib.rs SOLO intestazione (niente soluzione),
  report/ vuoto, testsets/p1 e p2 dal sito. Generato in HandsOn/HO2/_GENERATO_DA_CLAUDE/: LEGGIMI.md (consegna + istruzioni)
  e testset_GENERATO.rs (runner [[test]] che lancia `handson2 <problema>` su stdin). P1 indici da 1, P2 da 0.
  Stesse regole di HO1: lo risolve A MANO, non toccare src/ né report/, non pubblicarlo.
- (11/11) L14 rifatta sulla registrazione (Lessons/L14/L_14.MP4, 90 min, messa lì da Octech; trascrizione L14_transcript.txt). Contenuto REALE del 02/11:
  ripasso ST + visita RangeSum, costo O(log n) nodi (casi di overlap, un solo "split", poi due cammini con fratelli facili: 4 log n, 2 log n col trucco),
  RMQ dinamico (argmin; sotto-intervalli disgiunti: cruciale per la somma, non per il min; Add(2,+7)), RMQ con occorrenze (Add(4,13)), Search(s)
  Θ(log n) vs binary search for the answer Θ(log² n) ("il segment tree va nella checklist"), solo ENUNCIATO di #occs (compito a voce: provarci).
  Il prof ha detto: "See you on Wednesday. Next week, no lecture" (conferenza): NESSUNA LEZIONE nella settimana 09-13/11.
  practice L14 = E56-E58 (workspace aggiornato). La pagina del corso ora ha righe 26/10 Segment Trees (opz. Nested segments con ST), 28/10 Applications,
  02/11 Lazy Propagation (opz. Circular RMQ CF 52C), 04/11 Persistency + Hands-On 2 (scadenza 22/11/2026).
- (11/11) L15 (mercoledì 04/11) PROVVISORIA E RICOSTRUITA su richiesta di Octech: nessuna registrazione, L15/notes.md è solo un promemoria. Contenuto
  ipotizzato = Segment_tree_2025.pdf p.9-19 (#occs con hash map, Successor con BST + fractional cascading, triplette con Fenwick, lazy propagation,
  persistent ST: tentativi 1-3). Crate l15 (occs, successor, triplets, lazy, persistent) nei members. Niente practice finché provvisoria.
  Quando arriva la registrazione L15: rifarla e aggiungere practice L15 (da E59); se alcuni argomenti non sono stati fatti, spostarli nella lezione giusta.
- (14/11) HO2: handoff in HandsOn/HO2/_GENERATO_DA_CLAUDE/HANDOFF_GENERATO.md (stato, bug segnalati, passi mancanti, limiti). Leggerlo prima di
  lavorare sull'HO2. Versione 6/11 spostata in _GENERATO_DA_CLAUDE/versione_6nov/. src/lib.rs del 14/11 = versione 6/11 rinominata:
  P1 3/11, unit test non compilano. Bug segnalati, non corretti. Report da scrivere (report/ vuota).
- (14/11) HO2 CONSEGNATO (email inviata da Octech). Codice corretto e report scritti da Claude su richiesta, dichiarato in Use of AI. Chiuso.
- (15/11) NOTE NUOVE DEL PROF (blog, 14/11/2026, scritte "con l'aiuto di un amico", cioè un'AI; il prof chiede di segnalargli errori):
  * Segment Tree: https://pages.di.unipi.it/rossano/blog/2026/segmenttree/ — copre L13-L15 in un testo unico (esempio A=[5,1,3,1,4,7,2,1]).
    La pagina del corso ora collega: 26/10 -> note, 28/10 -> #beyond-sums, 02/11 -> #range-updates-with-lazy-propagation, 04/11 -> #persistent-segment-tree.
  * Tiny but Mighty (pearls): https://pages.di.unipi.it/rossano/blog/2026/pearls/ — 100 prigionieri, duplicato, Floyd, Boyer-Moore,
    maggioranza dinamica (bit), Misra-Gries, scacchiera (anche "due caselle di colore diverso": collana/ciclo hamiltoniano) = L3-L8.
  Copie HTML in _routine/fonti/ (curl ORA funziona sia nel cloud sia sul Mac per pages.di.unipi.it). Figure: SVG in
  https://pages.di.unipi.it/rossano/assets/img/segmenttree/<nome>.svg -> rsvg-convert in figs_prof/ (pdf per il tex, png per claude_notes.md).
  Verificati codice (compila, test) e TUTTI i numeri degli esempi di entrambe le pagine: nessun errore trovato.
- (15/11) L15 RISCRITTA dalle note 2026 del prof (non più dalle note 2025): niente registrazione (Octech pensa che non uscirà), niente note sue.
  Contenuto = la parte delle note dopo l'enunciato di #occs: Beyond Sums (riassunto), #occs, successor (+merge sort tree, fractional cascading),
  triplette crescenti (due ST indicizzati per valore P/S), lazy propagation (codice del prof), persistente (3 tentativi, codice del prof),
  "why query the past" (count, k-esimo). Crate l15: prof_blog (codice del prof verbatim + test su tutti i suoi numeri), past, triplets::count_triplets_st.
  practice L15 = E59-E62 = gli esercizi in fondo alle note del prof (generic ST, search(p,s), lazy add+min, persistente "<= x" online).
  L14: aggiunta sezione "The prof's 2026 notes on this lecture" + l14::prof_blog (SegmentTree + search del prof, verbatim).
  PEARLS (L3-L8) NON ancora integrate nei PDF: da fare se Octech lo chiede (codice del prof verificato in cloud, non ancora copiato nei crate).
- (17/11) Registrazione L_15.MP4 (93 min) spostata da Download in Lessons/L15 (sha1 ok, originale cancellato). ATTENZIONE: i metadati
  (creation_time) dicono REGISTRATA LUNEDÌ 16/11/2026, non 04/11. Contiene SOLO: segment tree persistente (tentativi 1-3 sull'esempio
  della lavagna [3,1,-2,4,6,13,2,0], Add(3,10), Add(7,20); radice finale 57, alla lavagna prima 47) e Mo's algorithm (Powerful Array,
  Three or More, "do not start from scratch", ordinamento (i/√n, j), Θ((n+q)√n); pagine fatte "da Claude dai suoi appunti").
  #occs, successor, triplette e lazy NON sono in nessuna registrazione (probabilmente 04/11, non registrata).
  Su scelta di Octech tutto resta in L15: Part I (dalle note 2026, [not in the recording]) + Part II (dalla registrazione).
  Crate l15 + mo (codice del prof dal blog 2023/mosalgorithm, verbatim); practice L15 = E59-E64 (E63 = Powerful Array, compito a voce).
  Upload: lo staging di file > ~16 MB può fallire ("upload failed"/timeout): dividere con split (4-8 MB) e ricomporre con cat nel cloud.
  Prossima lezione: la registrazione successiva sarà L16 (lezioni dal 18/11 in poi).
- (19/11) L16 (mercoledì 18/11/2026, metadati: 18/11) fatta dalla registrazione (Lessons/L16/L_16.MP4, 58 min, tagliata all'inizio e alla fine;
  trascrizione L16_transcript.txt). Nuovo argomento: RMQ STATICO (obiettivo O(1) a query, Θ(n) spazio). Contenuto: Solution #1 tabella n² (build
  row-wise Θ(n²), proprietà min su intervalli sovrapposti), #2 SPARSE TABLE (codice Python del prof dalla lavagna, verbatim in Lessons/L16/prof/sparse_table.py;
  esempio A=[5,2,7,3,8,1,6,4], RMQ(0,6)=1 con k=2, T[0][2], T[3][2]; la tabella dice "posizione" ma il prof scrive i valori; msb in O(1): CPU, tabella 256, Knuth/de Bruijn;
  niente update), #3 blocchi di log n + sparse table su A' (Θ(log n), Θ(n), "inutile" rispetto al segment tree), #4 solo l'inizio: titolo "Cartesian tree",
  digressione sulla forma di un albero in 2n bit (puntatori n log n, layout a heap solo se completo, parentesi bilanciate, perdita sinistra/destra,
  lower bound ~2n, navigazione con rank/select, rappresentazione per livelli con gradi in unario). DOMANDA DEL PROF a fine registrazione: quanti bit nella
  rappresentazione per livelli? (E68; risposta solo in soluzioni). Nessuna nota del prof sul blog per RMQ; pagina del corso: nessuna riga per 16/11 e 18/11.
  Crate l16 (full_table, sparse, blocks, msb, bp, cartesian [extra preview]) + practice E65-E68, workspace aggiornato.
  Download: L_16.MP4 copiata (sha1 identico) ma NON cancellata (cancellazione negata in automatico): chiedere a Octech.
  Prossima lezione: fine di Solution #4 (Cartesian tree, RMQ = LCA, blocchi piccoli); in L17 non rifare sparse table/blocchi.
- (24/11) L2 (lunedì 21/09/2026) fatta dalla registrazione (Lessons/L2/L_02.MP4, 98 min, spostata da Download, sha1 ok, originale cancellato col permesso).
  Prima c'erano solo notes.md, naive_sol.py, practice E04-E06 di Octech. Ora: L2.tex/pdf (include SlidingWindowMaxima.pdf p.2-6 da ../L3), board/, claude_notes.md,
  L2_transcript.txt, src/claude.rs (codice del blog 2023/swm verbatim + soluzioni della lavagna) con `pub mod claude;` aggiunto in fondo al lib.rs di Octech.
  Contenuto REALE: solo SWM (banale, max-heap, heap con puntatori Θ(n log k) "mai farlo", lazy delete Θ(n log n), problemi classici, B-tree, predecessor, BST Θ(n log k)).
  Trapping Rain Water NON fatto a lezione (assegnato da pensare, discusso in L3). Practice E04-E06 non toccata.
- (24/11) L17 (lunedì 23/11/2026, metadati: 23/11, 99 min completa) fatta dalla registrazione (Lessons/L17/L_17.MP4, Download ripulito). Note nuove del prof:
  https://pages.di.unipi.it/rossano/blog/2026/rmq/ (copre L16+L17+colored range queries; la riga del corso 18/11 le collega; nessuna riga per 23/11).
  Contenuto: annunci (note nuove, feedback; prossime lezioni DP, greedy, forse grafi), ripasso #1-#3 + esperimento proposto (#2 vs #3: fatto, bench_rmq),
  BP (findopen/findclose, sottoalbero, primo figlio, fratello), etichette L/R, LOUDS (001 001 01 01 1 1 1, 2n-1 bit: risposta alla domanda di L16 = E68), 2 bit per nodo
  (11/10/01/00), DFUDS solo nominato, lower bound per conteggio (stringhe 2^n, binom(n,z), posting list), Solution #4 (blocchi 1/4 log n -> sqrt n alberi -> tabella),
  albero cartesiano su [2,1,1,3,2,2,1,2], RMQ = LCA con prova; colored range query SOLO enunciato (soluzione con RMQ "prossima lezione"; codice Python già sulle pagine
  della lavagna -> Lessons/L17/prof/distinct.py). Crate l17 (prof_blog verbatim, trees, cartesian, block_rmq, blocks3, bin bench_rmq) + practice E69-E72, workspace aggiornato.
  Prossima lezione (L18, 25/11): colored range queries con RMQ (note del prof, sezione "RMQ as a building block"); in L18 non rifare Cartesian tree/LOUDS.
  Prossimi esercizi practice da E73.
- (28/11) L6 (lunedì 05/10/2026) RIFATTA SULLA REGISTRAZIONE: L_06.MP4 (99:35, metadati 05/10) scaricata da Octech/Claude da Teams (canale Generale ->
  Condiviso -> Class Materials, profilo Chrome dell'università = "Browser 2" in Claude in Chrome), spostata in Lessons/L6 (sha1 ok, originale in Download cancellato).
  Contenuto REALE: ripasso Boyer-Moore, insert sì/delete no, contatori per bit (Θ(n log u), Θ(log u); domanda aperta SIMD/branch misprediction: "se lo fate in Rust
  mandatemi una mail" -> E73), cancellazioni (esempio -> 011 = 3, pareggio), Misra-Gries (router/IP, storia, pseudocodice, ammortizzamento: costo del decremento
  caricato sull'occorrenza precedente di k; lezione generale sui loop annidati), puzzle scacchiera SOLO enunciato, checklist di tecniche, auto/carburante SOLO
  enunciato, binary search for the answer (predicato T..TF..F), social distancing (idee degli studenti = euristiche; BS su d + greedy Θ(n+c); domanda "log ℓ si
  migliora", risposta in L7). Alice & Bob, codice binary search, sqrt, exponential search NON fatti: in appendice di L6.pdf. practice L6: aggiunto E73.
  Cartella Teams: registrazioni L_02..L_17 (niente L_01, niente lezione del 04/11, L_18 del 25/11 non ancora caricata al 28/11). Prossimi esercizi da E74.
- (02/12) L18 (mercoledì 25/11/2026, metadati 25/11, 86 min) e L19 (lunedì 30/11/2026, metadati 30/11, 103 min) fatte dalle registrazioni
  (copiate in Lessons/L18, L19 con sha1 identico; gli originali in Download NON cancellati: cancellazione negata in automatico).
  Nessuna notes.md di Octech per L18/L19. L18: ripasso, colored range queries (Mo, n^3, segment tree di insiemi Θ(k log n)/Θ(n log n), P e "muro",
  albero cartesiano di P verde/rosso ≤ 3k, un albero solo non basta, albero del sottoarray costruito al volo con RMQ), annunci (HO3 = feedback su una nota
  del prof; 22 lezioni in tutto, 3-4 di DP poi greedy; esame quando si vuole via email/Telegram), salti tra inversioni CF 2031D SOLO impostato ("fino a lunedì",
  "non lo chiederò all'esame"; L19 non l'ha ripreso; soluzione nelle note 2026/rmq, nuova sezione "The Cartesian Tree as a Lens"). Crate l18 (prof_blog verbatim
  con group_max, colored, jumps) + practice E74-E77. L19: inizio DP (Fibonacci naive/memo/bottom-up/matrice, stringhe senza due zeri consecutivi, tassellazioni
  2×n, rod cutting, cammini min/max su DAG), codice Python della lavagna in Lessons/L19/prof/dp_board.py. Compiti a voce: rod cutting come DAG (E81) e
  Facebook Robber (E82): in L19.pdf solo suggerimenti, soluzioni in practice/soluzioni. Crate l19 + practice E78-E82. Prossimi esercizi da E83.
  Note del prof sulla DP non ancora uscite. Pagina del corso: nessuna riga dopo il 18/11. Mandatory = in grassetto sulla pagina: Tree and Queries (16/11)
  NON è mandatory (L17.pdf lo diceva per errore). Dispensa: capitoli 20 (colored range queries, salti) e 21 (DP 1), codice in Dispensa/codice/src/colori.rs e dp.rs
  (cargo test -p dispensa ok), 120 pagine. Per sovrascrivere file esistenti sul Mac: `cat nuovo > vecchio` (tar/mv non possono, niente unlink).
- (08/12) L20 (mercoledì 02/12/2026, metadati 02/12, 95 min) fatta dalla registrazione (Lessons/L20/L_20.MP4, spostata da Download con sha1 e
  cancellazione autorizzata). Fonti anche: Lessons/L20/notes.md (Octech) e Lessons/L20/dp_template.pdf = il MAZZO DI SLIDE VUOTO del prof per tutta la DP
  (38 slide: Fibonacci ... rod cutting, DAG, robber, Snakes and Ladders, Min Cost Path, LCS, 0/1 knapsack, subset sum, coin change, fractional knapsack,
  Pairs of Coins #1-#3, LIS (anche n log n), Longest Bitonic Subsequence, Erdős–Szekeres, Largest Independent Set on trees): usarlo per gli esempi esatti.
  Contenuto L20: ripasso (0-26), DAG come metodo, rod cutting come DAG e Facebook Robber (DAG completo Θ(n²) -> potato a 2n archi Θ(n)) = soluzioni dei
  compiti di L19, Snakes and Ladders (dato come esercizio; tabella letta dal disegno: scale 3->22, 5->8, 11->26, 20->29, serpenti 27->1, 21->9, 17->4, 19->7;
  risposta 3; ha cicli -> BFS), Min Cost Path (solo impostato, risposta 7), LCS completa (tabella, ricostruzione). Crate l20 + practice E83-E86.
- (08/12) L21 (lunedì 07/12/2026) PROVVISORIA: niente registrazione; da Lessons/L21/notes.md + esempi del template (p. 20-27): 0/1 knapsack, subset sum,
  coin change (nelle note la formula usa la riga sopra: segnalato, quella giusta usa la stessa riga), knapsack frazionario, Pairs of Coins solo enunciato.
  Crate l21 (knapsack, subset_sum, coin_change, fractional, pairs brute). Niente practice finché provvisoria: quando arriva L_21.MP4 rifarla e aggiungere
  practice da E87. Dispensa: capitoli 22 (DAG + LCS) e 23 (knapsack, provvisorio), codice dp_dag.rs e zaino.rs, 130 pagine.
