# Hands-On 3 — Revisione delle note "Applications of Binary Search"

Note: https://pages.di.unipi.it/rossano/blog/2023/binarysearch/
Scadenza: 10/01/2027.

Questo file è tuo: lo scrivi tu. Annota subito, mentre leggi, ogni punto in cui ti blocchi: dopo non te lo ricordi più.

## 0. suggerimenti per la nota in questione + 1. Punti poco chiari
1) migiorare lo stile:
    - impaginazione che mostra il testo a sinistra anziché al centro lasciando molto spazio vuoto a destra sullo schermo del mio mac 
        OSS : su iphone è impaginato correttamente
    - aggiungere la data dell'ultima review / modifica :ad ora vedo solo che son create nel 2023 e per quanto probabilmente non avranno ricevuto cambiamenti radicali è sicuramente rinquorante sapere che son mantenute e riviste negli anni e soprattutto che son ancora attuali e valide nell'anno corrente.
    - parole in grassetto, sottolineate, (specialmente) evidenziate con una legenda di colori aiutano a memorizzare (almeno a me)

2) motivare la complessità O(log n) dell'algoritmo banalmente facendo presente che è possibile vedere la ricerca come il prosequio per livelli di un albero binario con n foglie ed altezza log n : ad ogni liv si fanno dei check in O(1) per un totale di log n livelli, da cui O(log n)
    - possibile intuizione: considerare un albero binario rovesciato dove le foglie sono gli elementi dell'array A ed ogni nodo interno banalmente è uno dei valori di A anch'esso (ed è una possibile soluzione), ad ogni liv si dimezzano le possibili soluzioni rimanenti (ammissibili) fino ad arrivare alla root, che corrisponde alla soluzione del caso pessimo -> alla root poi si ha o meno la soluzione cercata (la chiave in A)

3) aggiungere link e riferimenti esterni a video / paper o altro 
    - può esser utile per argomenti "non centrali" come ad esempio "Divide-and-Conquer Paradigm" in questa nota
    - anche solo la visualizzazione di un esecuzione di un algoritmo può aiutare molto  
        - https://www.youtube.com/watch?v=E6IOrZUpvSE&pp=ygUmYmluYXJ5IHNlYXJjaCBhbGdvcml0aG0gdmlzdWFsIGV4YW1wbGU%3D
        - https://www.youtube.com/watch?v=MFhxShGxHWc&pp=ygUmYmluYXJ5IHNlYXJjaCBhbGdvcml0aG0gdmlzdWFsIGV4YW1wbGU%3D 

4) "a divide-and-conquer-based algorithm follows three main steps:", poi c'è un elenco puntato: valuterei di sostituirlo con un elenco numerato e di affiancare il tutto con un esempio banale (teoria + pratica affiancata personalmente mi aiuta molto a comprendere) e/o un esempio grafico o una figura a riguardo. 

5) Binary Search Implementation -> Solve
    -> insisterei sul punto chiave a liv di consistenza che permette di scartare metà dell'array corrente: l'array iniziale e ogni sub array considerato via via è ordinato

6) "Combine: There is nothing to combine. The algorithm simply reports the final answer."
    -> aggiungerei un banale "in this case" (è sottointeso, ma interrompendo la lettura e riprendendola da lì e leggendo "Combine: there is nothing to combine" mi ha fatto un effetto strano)

7) fn binary_search (codice):
    - references a come funzionano i generics (per quanto dovrebbe esser scontato per uno studente di informatica magistrale), a come funzionano i traits in rust (meno scontato) ed a come Ord sia necessario qui penso possano aiutare (anche banali link esterni sulle parole stesse nelle descizione)
    - "The method cmp returns an Ordering between two elements, in our case the key we are looking for and the element in the middle": ho dovuto leggerlo più volte (almeno 3) per capire che la chiave e l'elemento nel mezzo si riferivano a "two elements"
    - "We use the result of this comparison to check for a match or to move either low after middle or high to middle" : penso sia poco chiaro, dal codice lo comprendo meglio ed ho l'idea di come funziona a priori (prima di legger queste note), ma scritto così non è molto chiaro che :
        - se la chiave comparata al middle è lo stesso valore allora si è trovato quel che cercavamo (la key) e si ritorna 
        - se la key è < middle allora occorre cercare in [low, middle] e di conseguenza high = middle
        - se la key è > middle allora occorre cercare in [middle+1, high], di consegueza low = middle+1 (middle è già stato confrontato)
    - "Note that the position high is not included in the range", ok, sarebbe bello capire perché qui 
    - nota (extra) sul perché la versione ricorsiva è sconsigliata è apprezzabile (inutile sprecare spazio sullo stack per le chiamate ricorsive se non ce ne è necessità, inoltre è anche meno leggibile e più difficile da comprendere a liv di come è scritto il codice)
    - apprezzato molto l'osservazione su middle = low + (high - low)/2 anziché middle = (low + high) / 2 con relativa spiegazione 
        - avevo dato per scontato l'uso di middle = (low + high) / 2 nel codice, quindi non avevo notato l'altra forma effettivamente usata
        - suggerisco comunque uno stile migliore tipo "• OBS:" o qualcosa del genere per marcare ciò, eventualmente anche con un tab rispetto al margine sinistro

8) seconda implementazione di binary_search :
    - "note that high is excluded", anche qui apprezzerei una breve motivazione, altrimenti la domanda "perché?" viene spontanea 
        - immagino che la risposta sia che se la chiave non viene trovata e la sua posizione sarebbe come ultimo elemento dell'array così inizializzando high si ha la risposta corretta 
    -  anche "exercise" a liv di stile può esser utile averlo marcato, così a prima vista so quello che devo fare se voglio esercitarmi
    - "it returns the index of the partition point of a slice that is partitioned according to the given predicate (all elements satisfying it come first)." non mi è molto chiaro, ritorna il punto (posizione, index) preciso in cui un predicato smette di esser valido? (un esempio varrebbe più di mille parole qui)s

9) Binary Search the Answer : 
    - la spiegazione iniziale del problema si comprende (considerato che la ho già in mente), ma anche qua un rimando grafico aiuterebbe molto 
    - "When no assumptions are made about the predicate, we cannot do better...", forse può esser più chiaro dire che il predicato non ha proprietà particolari (es predicato è "esser < x" in un array ordinato)?
    
10) codice binary_search_range : 
    - aggiungerei link a spiegazione di come funziona la keyword "where" in Rust, non è banale (specialmente per chi vede Rust per le prime volte)
    - può esser apprezzabile una nota/commento sul perché low ed high vengano ridefiniti internamente come mut anziché usare direttamente i parametri 
    - a prima vista l'uso di FromPrimitive non è chiaro, anche qua link a fonte / rustBook / crate è utile e spiegazione / nota del perché non posso usare banalmente 2 sarebbe apprezzata 
    - (marginale) "pred" può esser mis-interpretato come predecessor anziché predicate in pred(middle)
    - "low = middle + T::one();" non mi è chiara a prima vista
        -> T è il tipo che ha trait Num (etc), quindi immagino che T::one() mi dia "un'unità" di T o qualcosa del genere (?)
    - "We use the external crate Num to require some basic arithmetic operations for type T", ok, tipo?

11) sqrt code : 
    - v.saturating_add(1) cosa fa e perché va usato?
    - la deferenziazione |x| è un altro concetto che non darei per scontato
        - i ragazzi sono pigri, gli informatici (che ottimizzano) son ancora più pigri: un ragazzo che studia informatica che vede qualcosa che non comprende subito in un codice è probabile che non si metterà a sviscerarlo a meno che non gli è essenziale
    - l'impaginazione che mostra "x).unwrap()" a capo non aiuta a capire che .unwrap() è sul risultato di binary_search_range 
        - e non sarebbe male specificare che fare unwrap a meno di non esser certi del risultato non è una buona pratica, ma qui si è certi che il risultato esista (=> binary_search_range restituisce Some(answ))
    
12) social distance 
    - qui si che un riferimento grafico è utile, senza è molto più complesso avere chiaro come funzioni il problema 
    - "As the candidate answers range from 1 to s , where s is the distance between the leftmost and the rightmost extreme, the solution takes θ(log s) evaluations of the predicate." -> estremi dell'intero range? nei setting del problema si fa riferimento a "sequence of mutually-disjoint intervals", quindi qua non è chiarissimo.
    - "we first sort the intervals" : per lunghezza? 
    - la parte sul costo della valutazione del predicato l'ho dovuta leggere almeno un paio di volte per comprenderla, penso che possa esser spiegata più chiaramente e magari con un supporto grafico
    - il running time se fosse costruito e motivato per parti per arrivare al ris finale sarebbe più chiaro (e sarebbe più chiaro il perché)
    
13) select_intervals (codice) : 
    - ".fold(0, |acc, interval| acc + interval.1 - interval.0 + 1)" apprezzerei fosse spiegato cosa fa fold / ci fosse link a riferimento / rustBook ed inoltre non è banale capire subito la parte "|acc, interval| acc + interval.1 - interval.0 + 1" (non l ho compresa senza aiuto di Claude/Gemini...magari sempre perché sono un ragazzo che fa informatica ma è pigro)
        - stesso discorso per : 
            • "sort_unstable"
            • let span = intervals[intervals.len() - 1].1 - intervals[0].0;
    - concetto di clousure dato per scontato e senza reference 

    risoluzione : 
        • fold() è la reduce() in rust, parte da un accumulatore (0) ed esegue una clousure per ogni elemento prendendo l'accumulatore e l'elemento attuale come argomenti per restituire il nuovo valore dell'accumulatore; così facendo finché non rimane un elemento solo (come la reduce)
        • ".fold(0, |acc, interval| acc + interval.1 - interval.0 + 1)" va a calcolare la somma totale dei punti interi disponibili in tutti gli intervalli (disgiunti) 
            -> Se la somma totale $l$ è minore del numero di punti $c$ da piazzare (l < c), è matematicamente impossibile piazzare tutti i punti => ritorno None
        •  Perché "|acc, interval| acc + interval.1 - interval.0 + 1" : 
            - acc (accumulator) è la somma parziale accumulata fino all'intervallo precedente (parte da 0)
            - interval:(usize,usize) mappa in una tupla inizio (interval.0) e fine dell'intervallo (interval.1)
            - "interval.1 - interval.0 + 1" = quantità di num interi in intervallo inclusivo [a,b]
                -> Esempio: nell'intervallo [3, 5] ci sono i numeri 3, 4, 5, quindi 5 - 3 + 1 = 3 elementi
                    -> Senza il + 1 si conterebbero solo gli spazi tra i numeri, non i punti stessi
        • Perché si usa sort_unstable (perché "unstable")
            -> Per applicare la strategia greedy gli intervalli devono essere ordinati in base al loro estremo iniziale (interval.0)
            -> unstable non garantisce che due elementi considerati uguali mantengano lo stesso ordinamento relativo che avevano prima di esser ordinati (prima della chiamata del metodo)
                -> in questo caso non mi serve mantenere ordinati elementi (intervalli) uguali, di conseguenza la versione unstable è migliore poichè più veloce e non alloca memoria extra sul heap rispetto a sort()
        • Cos'è "span = intervals[intervals.len() - 1].1 - intervals[0].0" : 
            -> È la distanza massima teorica possibile tra il primo e l'ultimo punto
                -> Dopo l'ordinamento, "intervals[0].0" è il punto più a sinistra in assoluto, mentre "intervals[intervals.len() - 1].1" è il punto più a destra in assoluto
            -> span definisce quindi l'estremo superiore del range in cui la ricerca binaria cercherà la distanza ottimale d
        • Come funziona il concetto di closure e cosa permette di fare qui : 
            -> Una closure in Rust è una funzione anonima "(|parametri| -> tipo_ritorno { corpo })"" che può catturare variabili dall'ambiente circostante in cui è definita
            -> Qui pred cattura per riferimento immutabile sia intervals che c dal contesto di select_intervals. 
                -> binary_search_range so aspetta pred che accetti un solo param, ossia d:usize e restituisca bool. La clousure permette di non modificare la firma di binary_search_range per passarle anche inervals e c:pred (li mantiene nel proprio ambiente)
        • Come funziona pred : 
            -> pred(d) mappa "è possibile piazzare almeno c punti in modo che la distanza tra due punti consecutivi sia almeno d?"  
                1) mette il primo punto ad inizio del primo intervallo (ossia più a sx possibile)
                2) scansiona (scorre) tutti gli intervalli in ordine
                3) procede con il while finché non ha piazzato tutti i c punti (cnt < c), cerca il punto valido più a sx nell'intervallo corrente. 
                    un punto è valido seValid : 
                    - almeno a "last_selected + d" per rispettare distanza minima
                    & appartiene ad intervallo corrente (non può iniziare prima di interval.0)
                    => pos ottimale = "interval.0.max(last_selected + d)"
                        se pos ottimale <= fine intervallo (ossia interval.1) allora il punto è valido, si aggiorna last_selected a questa nuova pos ottimale e si incrementa cnt per poi riprovare nello stesso intervallo 
                4) Esito: Alla fine del ciclo, se cnt >= c, significa che la distanza d è fattibile (true) e la ricerca binaria proverà a cercare una distanza ancora più grande; altrimenti restituisce false e la ricerca binaria proverà con una distanza più piccola

## 2. Altri problemi risolvibili con la tecnica

<!-- Una voce per problema. Prima di inserirlo, risolvilo davvero. -->

### Problema N — nome
- Link:
- Come si applica la tecnica (predicato, monotonia, intervallo di ricerca, costo):
- Risolto da me? (sì / no, con link alla submission se c'è)
