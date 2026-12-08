0/1 Knaspack : 
    n items with a weight w_i each, total capacity C as input 
    goal : find best subset/selections of the items that fit the capacity
    -> weight to respect and value to maximize (maximization with constraint)
    0/1 => each item is selected or not (not partial/fraction selections and no duplicate selection of the same item)
    
    • NP-complete problem, NP hard to find the solution 
        -> pseudo-polynomial, exist a sol that runs on polynomial time but it depends by the parameters (in this case depends by capcity and weights -> if weights are integers and the capacity is small respect to n)

    running rime : θ(n*C) or θ(n*W), W = summaroty of weights 

    In the example possibilities are : 
        • item 1 + item 4 : 1+5 = 6 < 7 (C), value : 8
        • item 2 + item 3 : 3+4 = 7 = C, value : 9

    Subproblems:
        • smaller capacity C'
            OSS: roadcut : 
                try C' = C-i for each i : O(C') + v_i
                this strategy does not work here cause we can't select the same item more than once
            Una possibilità è mantenere un vettore binario che codifichi la soluzione, occorre mantenene uno per ogni possible soluzione.
                => quantità esponenziale : C*2^n 

        • smaller possibile selection of items 
    
    Mantengo solo i sotto insiemi che han ottenuto i risultati migliori:
        scelgo un solo item inizialmente, trovo la soluzione per ogni capacità, mantengo tale scelta per ogni soluzione per ogni capacità e continuo aggiungendo +1 alla quantità di item consientiti 
            C = 0 => O(0,*) = 0
            C = 1 => O(1,_) = 1
            C = 2 => O(1,_) = 1
            ...
    
    • Vincolo anche l'ordine degli item:
        per ogni capacità scelgo se aggiungere o meno l'item i, con i ordinati.
            -> una volta scelto item i con peso w_i poi considero il problema con capacità C-w_i ed item i selezionato 
                -> se non seleziono item i mantango capacità target 
        
        sol ottima con primi i items e capacità j 
        K(i,j) = max : 
            k(i-1, j - w_i) + v_i se inserisco i e se j-w_i >= 0
            k(i-1, j) se NON inserisco i |-> sol ottima che non prende i 
            0 se i == 0 o se j == 0

    -> Approccio bottom-up : item su righe, capacità su colonne 
        guardo nella cella sopra o cella sopra - v_i posizioni (se cella sopra-v_i è possibile come scelta) + v_i 

    Complessità θ(n*C)

Subset sum : 
    dato in insieme S di num positivi ed un target value V, c'è un subset t.c. la somma è V? 
    
    primi i numeri, v' è val target
    M(i,v') =  
        M(i-1,v') 
        or M(i-1, v' - v_i)
    
    => tab booleana


Coin change :   
    dati i valori delle monete c1...cn contare la quantità di possibili modi di fare k euro
    - ogni moneta può esser presa più volte con quantità arbitrarie
    - nella tab per includere un item più volte guardo le sol dei sotto problemi in cui l'item è già considerato, ossia quelle nella stessa riga oltre alle altre
    M(i,k) = M(i-1,k) + M(i-1, k-v_i)

Fractional Knapsack : 
    - posso selezionare frazioni di un item prendendo la corrispondente frazione del valore 
    - la sol approssima la variante 0/1 
    si calcola il ratio : v/w |-> val per unità di peso e si sfrutta un approccio gready su tale ratio
    l'ultimo item per cui non posso prenderlo intero lo divido e ne prendo la frazione
        tutti gli item son presi per intero tranne l'ultimo

    


Pairs of coins :
    date n coppie di monete ed un valore per ogni coppuia
    selezionare k monete che massimizzino il valore totale
    vincolo : posso selezionare la seconda moneta della coppia solo se ho una particolare moneta nella prima coppia
