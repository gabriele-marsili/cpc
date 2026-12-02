# **CPC — Lecture 19** **Dynamic programming** (1): Fibonacci (naive, top-down memoization, bottom-up, matrix power) $\cdot$ binary strings without two consecutive zeros $\cdot$ $2\times n$ domino tilings $\cdot$ rod cutting $\cdot$ shortest/longest paths on a DAG

> **Sources.** Recording `L_19.MP4` (file metadata: recorded **30/11/2026**; 103 min, complete) and its automatic transcript `L19_transcript.txt` (not revised; garbled in places); the prof’s board, which this time is a prepared slide deck with handwriting on it (`board/l19_*.jpg`); its Python code is copied verbatim in `prof/dp_board.py` (runnable). **No notes of the prof on DP yet** (“I will publish notes about dynamic programming soon”, L18) and **no notes of yours** for this lecture. Everything marked <sup>\[extra\]</sup> is mine.
>
> Code: `Lessons/L19/src` (`cargo test -p l19`): `fib` (naive with a call counter, memo, bottom-up, $O(1)$ space, matrix power), `counting` (strings, tilings, with brute force), `rod` (brute force, top-down, bottom-up, reconstruction of the cuts), `dag` (shortest/longest paths in topological order, the board example). Exercises: `Lessons/L19/practice`, E78–E82 (E81 and E82 are the two problems the prof left to think about).
>
> **Highlights:** **general / to remember** **good: works, efficient, correct** **bad: pitfalls, wrong ideas, costs** **definitions and key results**

> **Where we are.** L18 (25/11) closed RMQ (colored range queries) and set up the jumps-between-inversions problem (“until next Monday”): **this lecture did not come back to it**. **New topic: dynamic programming**, “three, four lectures, including today”. Fibonacci (1–48 min), two counting problems (48–71), rod cutting (71–89), the DAG view (89–100), two problems to think about (100–103).

# Fibonacci: why the naive recursion is exponential (1:15–17:30)

<div class="definition">

**$F_0=0$, $F_1=1$, $F_n=F_{n-1}+F_{n-2}$ for $n\ge 2$**: $0,1,1,2,3,5,8,13,21,34,55$ (“grows very quickly”).

</div>

    def Fib(n):
        if n == 0:
            return 0
        if n == 1:
            return 1
        return Fib(n - 1) + Fib(n - 2)

- **Cost**: $T(n)=O(1)$ if $n\le1$, **$T(n)=T(n-1)+T(n-2)+O(1)$**. Without the $O(1)$ it is the definition of $F_n$ itself: **the cost is proportional to $F_n$, exponential** (“it’s $2^n$ roughly”; <sup>\[extra\]</sup> precisely $\Theta(\varphi^n)$ with $\varphi\approx1.618$; `l19::fib::naive` counts **exactly $2F_{n+1}-1$ calls**).

- **Why it is bad**: one call generates two very expensive calls “making very small progress” ($n-1$, $n-2$), each almost as expensive as the parent.

- **And we recompute the same things**: $F_{n-2}$ is asked twice, $F_{n-3}$ three times, $F_{n-4}$ “many times”… **Store each answer the first time (“MemFib”) and reuse it.**

- With memoization the tree is pruned: **a long chain $n,n-1,\dots,1,0$ on the left, and every right child is a leaf** (its value is already stored, computed in the chain). **$\Theta(n)$ nodes.**

<figure>
<img src="board/l19_memo_tree.jpg" />
<figcaption>Board, 16:00: the recursion tree; green nodes are computed, red ones are found in <code>MemFib</code>, the crossed subtrees disappear; “How many nodes? <span class="math inline"><em>Θ</em>(<em>n</em>)</span>”</figcaption>
</figure>

# Top-down approach: memoization (17:30–28:00)

    M = [None] * (n + 1)

    def FibMemo(n, M):
        if n == 0:
            return 0
        if n == 1:
            return 1
        if M[n] is None:
            M[n] = FibMemo(n - 1, M) + FibMemo(n - 2, M)
        return M[n]

- **Top-down**: write the recursion as usual, **plus a table**: “if the sub-problem is still `None`, nobody computed it: compute and store it; in any case return what is stored”. It adds a base case: “already computed by someone”.

- **The table is indexed by the identifiers of the sub-problems**: one number here ($F_n$), **pairs of numbers in other problems** (e.g. knapsack: capacity and number of items) $\to$ a 2D table. **If the identifiers are not bounded $[0,\text{something}]$, use a hash map** (identifier $\to$ answer). Arrays are preferred “just because of time”.

- **What you have to prove**: (1) **a way to combine the answers of smaller sub-problems** into the answer of a bigger one; (2) **the number of distinct sub-problems is small**. **That number usually gives the complexity.**

- **“All the difficulty of solving a problem with DP is to write the recurrence.”** Once you have it, transforming it into code is easy.

- Trace of `FibMemo(10, M)`: the calls go $10\to9\to\cdots\to1,0$ (“a lot of times I’m saying I don’t have the answer”), then come back filling $M=[0,1,1,2,3,5,8,13,21,34,55]$. **$\Theta(n)$ time.**

<figure>
<img src="board/l19_fibmemo_array.jpg" />
<figcaption>Board, 30:20: <code>FibMemo(10, M)</code>, time <span class="math inline"><em>Θ</em>(<em>n</em>)</span>, the array <span class="math inline"><em>M</em></span> at the end and the calls</figcaption>
</figure>

<sup>\[extra\]</sup> In the code **`M[0]` and `M[1]` are never written** (the base cases return before): at the end $M=[\texttt{None},\texttt{None},1,2,\dots,55]$ (run `prof/dp_board.py`); the board shows them filled “just for convenience”.

# Bottom-up approach (28:00–36:10)

**“Would you implement it like this? Of course not”**: **Python would stop you** (too many recursive calls waiting: recursion limit), and it is expensive. **Bottom-up**: start from the bottom of the tree (the base cases) and come back to the root, filling the table directly. **“In practice we always use this approach.”**

    def FibBU(n):
        M = [0] * (n + 1)
        if n >= 1:
            M[1] = 1
        for i in range(2, n + 1):
            M[i] = M[i - 1] + M[i - 2]
        return M[n]

> **Recipe.** Define the recurrence; **translate it into the rule to compute an entry of a table from smaller, already computed entries** — **“transform parentheses into brackets”: $\textsf{Fib}(n)=\textsf{Fib}(n-1)+\textsf{Fib}(n-2)$ becomes $M[n]=M[n-1]+M[n-2]$** (a function call becomes a table access); fill the base cases separately; fill the table from the smallest sub-problems (left to right; for a 2D table, top-down row by row). The rule can be a min, a max, …

- **Time and space $\Theta(n)=\Theta(|M|)$**: in general **time linear in the size of the table**; **space often smaller**: in a 2D table an entry usually depends on the previous entries of its row and on the previous row (“this, this and this entry”), so **you can keep only the previous row and the current row**.

- The slide also asks **“Do we need the whole array?”** (44:40, not discussed) — <sup>\[extra\]</sup> no: two variables, $O(1)$ space (`l19::fib::two_vars`).

- **DP = divide and conquer $+$ memoization**, usable when **the number of distinct sub-problems is small**. In merge sort you can say nothing about how many distinct sub-arrays you sort: usually they are all different.

# Is DP magic? A faster Fibonacci (37:30–48:20)

**No**: **DP only exploits that there are few distinct sub-problems**, and gives a complexity proportional to their number. **Often a faster algorithm exists that exploits more properties of the problem.**

- Students: the closed formula with the golden ratio — **it needs real numbers**, and you must know which precision you need.

- **Powers in $O(\log n)$ multiplications** (divide and conquer): **$a^n=a^{n/2}\cdot a^{n/2}$ if $n$ is even, $a^{n/2}\cdot a^{n/2}\cdot a$ otherwise**; compute $a^{n/2}$ once: $n\to n/2\to n/4\to\cdots$, $\log n$ steps. It works for vectors/matrices too.

- **The matrix**: $A=\begin{pmatrix}1&1\\1&0\end{pmatrix}=\begin{pmatrix}F_2&F_1\\F_1&F_0\end{pmatrix}$, and **$A^n=\begin{pmatrix}F_{n+1}&F_n\\F_n&F_{n-1}\end{pmatrix}$**: “every time you multiply by $A$ you increase the indices by one” (proof: $A^n=A^{n-1}\cdot A$, by induction). So **$F_n$ in $O(\log n)$ multiplications of $2\times 2$ matrices**.

- **“Assuming the multiplications are cheap, which is not true in general, because the numbers grow quickly”** ($F_n$ has $\Theta(n)$ bits). In practice one computes $F_n$ modulo something.<sup>\[extra\]</sup>

- **The message**: naive $\to$ DP is an exponential improvement; DP $\to$ matrix power is *another* exponential improvement (linear $\to$ logarithmic), **from a completely different approach**. A DP solution is not necessarily the fastest one.

<figure>
<img src="board/l19_bottom_up_power.jpg" />
<figcaption>Board, 44:20: <code>FibBU</code>, time and space <span class="math inline"><em>Θ</em>(<em>n</em>) = <em>Θ</em>(|<em>M</em>|)</span>; on the right <span class="math inline"><em>a</em><sup><em>n</em></sup></span> by halving, <span class="math inline"><em>Θ</em>(log<em>n</em>)</span> multiplications</figcaption>
</figure>

# Binary strings without two consecutive zeros (48:40–68:00)

<div class="definition">

**How many binary strings of $n$ bits have no two consecutive zeros?** For $n=3$: `010, 011, 101, 110, 111`, so 5.

</div>

“Five minutes to think”: **think about the problem with a few examples, define the recurrence, then solve it** (top-down or bottom-up: “when you have the recurrence you already have the final solution”). **The recurrence must give the answer for size $n$ from the answers for smaller sizes, which you can assume you have.**

- **The students’ first approach**: count all $2^n$ strings and subtract the wrong ones ($2^{n-2}$ starting with `00`, …) — **double counting**: “you can put the error in any position and it may occur many times; a nightmare to exclude all the wrong cases”. **In combinatorics: either count exactly what you want, or start from the whole and remove the wrong cases. Here the first one, with DP.**

- **Fix the end**. A valid string of length $n$ ends with `1` or with `0`:

  - ends with `1`: **any valid string of length $n-1$** can precede it: $M(n-1)$;

  - ends with `0`: **not any valid string of length $n-1$** (if it ends with `0` you create `00`). The hard way: subtract those ending with 0. **The easy way: force what we want**: **the bit before the `0` must be `1`**, so the string ends with `10` and before it there is any valid string of length $n-2$: $M(n-2)$.

- **$M(n)=M(n-1)+M(n-2)$** — Fibonacci again (a student noticed). <sup>\[extra\]</sup> With $M(1)=2$, $M(2)=3$: **$M(n)=F_{n+2}$**.

- Sanity check with *all* binary strings: $B(n)=B(n-1)+B(n-1)=2B(n-1)$, $B(1)=2$ $\Rightarrow$ $B(n)=2^n$, “we rediscovered something very well known”. The only difference: **after a final `0` you cannot put any valid string**.

<figure>
<img src="board/l19_no_two_zeros.jpg" />
<figcaption>Board, 66:00: ending with <code>1</code> (any valid string of length <span class="math inline"><em>N</em> − 1</span>) or with <code>10</code> (any of length <span class="math inline"><em>N</em> − 2</span>); below, all strings: <span class="math inline"><em>B</em>(<em>N</em>) = 2<em>B</em>(<em>N</em>−1)</span>, <span class="math inline"><em>B</em>(1) = 2</span></figcaption>
</figure>

# Tilings of a $2\times n$ board with $1\times2$ dominoes (68:05–70:50)

**How many tilings of a $2\times n$ board with $1\times 2$ dominoes?** **Same reasoning: how can the last column be covered?** **One vertical domino** (left: $2\times(n-1)$) or **two horizontal dominoes** on top of each other (left: $2\times(n-2)$): **$W(n)=W(n-1)+W(n-2)$**, **$W(1)=1$, $W(2)=2$**.

- **Same recurrence does not mean the same numbers**: “if you see this recurrence it doesn’t mean it is the $n$-th Fibonacci number: it could be $n-1$, $n+1$, it depends on the base cases”. <sup>\[extra\]</sup> Here $W(n)=F_{n+1}$, above $M(n)=F_{n+2}$.

- <sup>\[extra\]</sup> Why the horizontal dominoes must come in pairs at the end: if the last column has a horizontal domino on top, the cell below can only be covered by another horizontal domino (a vertical one would stick out).

<figure>
<img src="board/l19_tilings.jpg" />
<figcaption>Board, 70:40: the last column is covered by one vertical domino (<span class="math inline"><em>n</em> − 1</span>) or by two horizontal ones (<span class="math inline"><em>n</em> − 2</span>); <span class="math inline"><em>W</em>(1) = 1</span></figcaption>
</figure>

# Rod cutting (70:55–88:40)

<div class="definition">

A steel rod of length $n$; **a piece of length $\ell\in[1,n]$ is sold for $p_\ell$** euros. **Find the cuts that maximize the total revenue.** Example: $p=(1,5,8,9,10,17,17,20)$ for $\ell=1,\dots,8$, $n=8$.

</div>

- **Reason like before: fix the end.** In the strings the last piece was one or two bits; here **the last piece can have any length $\ell=1,\dots,n$**: “which one? It depends on the numbers, we don’t know: **try all of them**”. Last piece of length 1: $p_1+R(n-1)$; of length 2: $p_2+R(n-2)$; …

- **$R(0)=0$,** . **The board writes $\ell\in[0,\dots,n]$**: $\ell=0$ would give $R(n)+p_0$, a circular term; the code (correctly) starts from 1.

- **$\Theta(n^2)$**: for every $i$ go back and test all the possible lengths, “a for loop with an inner loop to compute the maximum”.

<figure>
<img src="board/l19_rod_recurrence.jpg" />
<figcaption>Board, 81:00: fix the last piece, try every length, take the max</figcaption>
</figure>

    def rod(p, n):
        R = [0] * (n + 1)
        for i in range(1, n + 1):
            for l in range(1, i + 1):
                R[i] = max(R[i], R[i - l] + p[l])
        return R[n]

**Careful when you copy it: `R[i - l]` is an *ell*, not a one** (in the slide’s font they look the same). And $p$ must be indexed from 1 (`p[0]` unused).<sup>\[extra\]</sup>

<div class="center">

|                 |     |     |     |     |        |        |     |            |          |
|:----------------|:---:|:---:|:---:|:---:|:------:|:------:|:---:|:----------:|:--------:|
| $i$             |  0  |  1  |  2  |  3  |   4    |   5    |  6  |     7      |    8     |
| $p_i$           |  –  |  1  |  5  |  8  |   9    |   10   | 17  |     17     |    20    |
| $R[i]$          |  0  |  1  |  5  |  8  | **10** | **13** | 17  |     18     |  **22**  |
| best last piece |  –  |  1  |  2  |  3  |   2    | 2 or 3 |  6  | 1, 2, 6, … | 6 (or 2) |

</div>

- Filling the table (82:00–88:30): $R[2]=\max(1+1,0+5)=5$; $R[3]=\max(5+1,1+5,0+8)=8$; $R[4]=10$ (two pieces of 2); $R[5]=13$, **two possibilities: $2+3$ and $3+2$**; $R[6]=17$; $R[7]=18$; **$R[8]=22$** $=p_2+p_6=5+17$.

- **Remember which entry gave the max (an arrow back)**: **at the end, follow the arrows backwards to reconstruct the cuts**.

- <sup>\[extra\]</sup> **Pitfall in the reconstruction**: if you update the arrow only when the value strictly improves and all prices are 0, no arrow is ever set and the walk back loops forever (it happened to me in `l19::rod`: fixed by always accepting the first length tried).

<figure>
<img src="board/l19_rod_table.jpg" />
<figcaption>Board, 89:40: the table <span class="math inline"><em>R</em></span> with the arrows; <span class="math inline"><em>Θ</em>(<em>n</em><sup>2</sup>)</span> time</figcaption>
</figure>

# The DAG view: shortest and longest paths (88:59–100:40)

**Finding the right recurrence is most of the time hard: “there are no recipes”.** But **there is a way to automatize the task in many cases**:

> **Reduce the problem to a shortest (or longest) path on a directed acyclic graph (DAG).** These two problems are solved with DP, and **many (“actually all”) DP problems can be reduced to them** — not always the best way for our mind, but in many cases **“we no longer need to think about the recurrence: just translate the problem into a computation on a DAG”**.

<div class="definition">

Given a DAG with costs $c_{i,j}$ on the edges, find the shortest (or longest) path from a source to every node. **The nodes are already in topological order**: every edge goes forward.

</div>

- **Recall Dijkstra**: from the source, **relax** the outgoing edges: for an edge $(u,v)$, **the cost to reach $u$ plus $c_{u,v}$: if better than what $v$ has, replace it**. On a general graph you need a **priority queue** to extract the node with the smallest cost so far. **On a DAG no heap: visit the nodes left to right** (topological order).

- Example (board): $d=[0,+\infty,\dots]$; from 0: $d_1=5$, $d_2=3$; from 1: $5+2=7$ is worse than 3, nothing; $d_3=5+6=11$ … (the prof stopped here). <sup>\[extra\]</sup> Completing it: from 2, $d_3=\min(11,3+7)=10$, $d_4=3+4=7$, $d_5=3+2=5$; from 3 and 4 nothing improves: **shortest $=[0,5,3,10,7,5]$**; **longest $=[0,5,7,14,13,15]$**.

- **Longest path: same algorithm starting from $-\infty$ and taking the max.** **“The longest path in a general graph is difficult, in a DAG it is easy.”** Negative costs are fine on a DAG.

- **$\Theta(|V|+|E|)$** for both: linear in the size of the input. **With a quadratic number of edges, the cost is large.**

- **To make a DP faster, reduce the number of edges**: **prune edges “without touching them”**, by proving that some part of the graph has no impact on the shortest/longest path.

<figure>
<img src="board/l19_dag.jpg" />
<figcaption>Board, 97:40: the DAG of the slide (nodes in topological order), shortest <span class="math inline">[0,5,3,11,…]</span> while being filled, <span class="math inline"><em>Θ</em>(|<em>V</em>|+|<em>E</em>|)</span></figcaption>
</figure>

# Two problems to think about (99:41–103:10)

> **1. Rod cutting as a DAG.** “Solve the previous problem by reducing it to a *longest* path computation (it is a maximization problem). **What are the edges you have to put?** Think about it and you immediately realize that it is much easier than before.” (“Claude doesn’t realize that I needed more space to draw”: the slide “Rod cutting as a DAG, $n=4$” shows only the nodes $0,\dots,4$ and “edges and their weights”, to be filled.) $\to$ **E81**.
>
> **2. Facebook Robber** (“don’t try this at home”; “a problem given by Facebook at a coding interview”). **Houses in a row, house $i$ holds $r_i$ euros; rob as much as possible, but never two adjacent houses** (the alarm of a robbed house wakes up the neighbours). Example $[2,7,9,3,1,5,8]$. The prof asks: **(1) define the recurrence; (2) improve it to get a faster algorithm; (3) solve it as a longest path on a DAG; (4) reason on the DAG to improve it.** $\to$ **E82**.

**Hint** <sup>\[extra\]</sup> (only a hint, the solutions are in `practice/soluzioni`: for 1, ask yourself what a node should represent (“how much of the rod is already sold”) and what an edge is; for 2, “is house $i$ robbed or not?”, and on the DAG ask which long jumps are never useful.)

# Exercises

> **Course page (checked 02/12/2026): no row for 30/11/2026** (the last row is the one of 18/11/2026): nothing new; **no DP notes and no DP exercises yet**.
>
> **Spoken today**: rod cutting as a longest path on a DAG (E81); Facebook Robber: recurrence, improvement, DAG (E82).
>
> **Still open, from earlier rows of this year’s table**: **Powerful Array** (CF 86D), mandatory, row of **16/11/2026**; **Nested Segments with segment trees**, mandatory, row of **26/10/2026**; **Nested Segments** (CF 652D), mandatory, row of **21/10/2026**; **Update the Array** (SPOJ UPDATEIT), mandatory, row of **19/10/2026**; optional: Tree and Queries (16/11), Circular RMQ (02/11). From L18: the jumps between inversions (“by next Monday”, not taken up again; solution in the RMQ notes).
>
> **Practice L19**: E78 $F_n \bmod m$ with the matrix power (iterative), E79 strings and tilings (same recurrence, different base cases), E80 rod cutting with the cuts, E81 rod cutting as a DAG, E82 Facebook Robber.

# Next time

**More dynamic programming** (lecture of Wednesday 02/12; in total 3–4 lectures of DP, then greedy algorithms in the last one). Probably the solutions of the two problems above.
