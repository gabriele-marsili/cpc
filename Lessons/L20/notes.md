DP : 
- divide and conquere approach 
- avoid to repeat computation of subproblems to avoid slow algo 
- example : Fibonacci 
    - 2 base cases 
    - a recursive fn for 2 cases : F(n-1), F(n-2) <- subproblems 
    - combine (sum results of subproblems)
    - time depends by the recurrence n -> n-1 and n-2 (very expensive)
    - recurrence tree visualization allow us to notice that most (results of) subproblems are repeated 
        -> n-1 one time, n-2 two times, n-3 three times etc 
        -> avoid to recompute them using DP, store the solution of each subproblem computing it only once 
            -> remains only the left chain from n to 0 => θ(n) nodes 
            -> use a table if subproblems can be numbered from 1 to m or a 2/3D matrix, if subproblems can't be numbered then use a hashtable (hash for identifiers of subproblems)
    
    => top-down approach : memoization 
        # of computations proportional to # of distint problems (proportional to n in Fibonacci) => θ(n)
        start from the last part of the arr, come back to pos 0 then fill up to n
        OBS : starting from the end of the table require a lot of recursive calls 

    => better approach : bottom up approach 
        -> avoid recursion starting from the bottom (base case) of the tree and then go upword. 
            -> time : θ(n) / θ(|M|) ; space : θ(n) / θ(|M|)
        
Rod cutting : 
    steal rod to cut in picies from 1 to n, sell each piece at a price related to its lenght, maximize the revenue.
    R(0) = 0
    R(n) = max for l in [0,..,n] {R(n-l) + P(l)}
        remove last part of any possible length and assume to know the solution for the other part 
    use an array R, pos i |-> go back in the arr and add the lenght l that allows you to reach i 
        -> time O(n^2)
    
    computing the shortes/longest path on a DAG -> time proportional to # of nodes + # of edges : θ(|V|+|E|)

    think the sol of some problems as solving shortes/longest path on a DAG.
    ex: rod of lentht 4 -> R = [0,1,2,3,4]
    • create a node for each number 
    • for each node add an edge to the following vertexes (0->1, 0->2, 0->3, 0->4, 1->2, 1->3, 1->4 etc)
        we're creating a weighted DAG : put in each edge the revenue obtainable with the cut of that length
            es : 2->4 => p4-2
        edges |-> all possible ways to cut (and also dependencies of sub problems in DP context sawing them in reverse orentation)
        a path |-> a possible way to cut our rod (solution)
        for each path just sum the weights => revenue of that path
            we're searching for the longest path

Facebook robber (puzzle) : 
    we're on a street with n houses, for each of them we've # of money inside the house, you're a rubber and you've to steal the max quantity of money. Constraint : can't steel 2 following houses 
        • consider a fake source and fake destination 
        • house |-> node, edges between nodes 
            -> with revenue = node we're reaching => staring node has no revenue, it's not considered, so add a fake source to avoid this.
                -> I don't know where to start form and starting from a node not consider directly it's value
                -> consider a fake source that's linked with each node, all the paths must start from it
                -> using a fake destination reachable from each node is easier to consider the shortest/longest path from s to d
        • running time θ(n^2) time
        • delete worst soutions just don't considering any edge i->k that has a possible path i->j->k that's admissible, if I can reach k by i passing by j then is surely better that directly go from i to j (if we're considering only positive weights on the edges and we want to maximize)
            -> # of edges becomes 2n -> θ(n) time

Snakes and ladders : 
    go from 0 to last value n throwing dices, stairs move you up, snakes move you down.
        given the config of the game then find the min quantity of throws to win the game

Min Cost Path : 
    given a matrix A(n x m) of integers, find a path of min cost from top-left to bottom-right, moving only right or down.
        each el |-> node, then put edges from possible moves
        fake source before first node that goes into the first node.


------- classic problems : 


Longest Common Subsequence (LCS):
    Subsequence = ordered selection of the element in the squence 
    solvable with shortest/longest path in DAG, but is not convinient.
    Solution θ(n*m)
        - what are the subproblems 
            LCS (S1[1...i], S2[1...j]) 
        - how to combine them 
            LCS (S1[1...i], S2[1...j]) = 
                case 1) c1 == c2, then LCS(i,j) = 1+LCS(i-1, j-1) 
                case 2) c1 != c2, then LCS(i,j) = max(LCS(i,j-1), LCS(i-1,j))

            
        recurrence : LCS(i,j) = 
            • 0 if i == 0 or j == 0
            • 1+LCS(i-1, j-1) if c1 == c2
            • max(LCS(i,j-1), LCS(i-1,j)) otherwise 

    bottom up approach : use [] instead of () for memoization 
    
    fill the nxm matrix rowise after base cases and for each non matching cases take the max from up or left, for matching add 1 to the left up diagonal element 

    time : θ(n*m), space θ(n*m)


                
