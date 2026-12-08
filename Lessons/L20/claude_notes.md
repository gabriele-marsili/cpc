# **CPC — Lecture 20** **Dynamic programming** (2): recap $\cdot$ **DAGs as a method**: rod cutting as a longest path, Facebook Robber ($\Theta(n^2)\to\Theta(n)$ by pruning edges), Snakes and Ladders, Minimum Cost Path $\cdot$ **Longest Common Subsequence**

> **Sources.** Recording `L_20.MP4` (file metadata: recorded **02/12/2026**; 95 min, complete) and its automatic transcript `L20_transcript.txt` (not revised); the prof’s board, written on his slide deck (`board/l20_*.jpg`); **the blank deck itself**, `dp_template.pdf` (38 slides, the whole DP part of the course: used here for the exact examples); **your notes** `notes.md`, taken in class (checked against the recording: §<a href="#sec:yournotes" data-reference-type="ref" data-reference="sec:yournotes">7</a>). **Still no notes of the prof on DP on the blog.** Everything marked <sup>\[extra\]</sup> is mine.
>
> Code: `Lessons/L20/src` (`cargo test -p l20`): `rod_dag`, `robber` (complete and pruned DAG, recurrence), `snakes`, `min_cost_path`, `lcs` (table, reconstruction, two rows), `dag`. Exercises: `Lessons/L20/practice`, E83–E86 (rod cutting as a DAG and Facebook Robber are E81–E82 in `Lessons/L19/practice`).
>
> **Highlights:** **general / to remember** **good: works, efficient, correct** **bad: pitfalls, wrong ideas, costs** **definitions and key results**

> **Where we are.** L19 (30/11) introduced DP and left two problems: rod cutting as a DAG and Facebook Robber. This lecture: a long recap (0–26 min), **the two problems solved** (26–54), Snakes and Ladders (given as an exercise, 54–57), Minimum Cost Path (57–61), and the first “super classic” problem, **LCS** (62–94). Next: knapsack and variants (L21), then LIS, then greedy.

# Recap of L19 (0:00–26:00)

- **DP = divide and conquer where the sub-problems repeat**: base case(s), a recursive step that solves two or more sub-problems, a way to combine them (for Fibonacci, the sum). **Fibonacci by recursion makes “very small progress”** ($n\to n-1, n-2$): a huge tree in which $F_{n-2}$ appears twice, $F_{n-3}$ three times, …; merge sort halves the size, so it is fine.

- **Store each answer once**: only the left chain $n\to0$ remains, plus a leaf on the right of each node: $\Theta(n)$. **Table**: an array if the sub-problems are numbered $1..n$, a 2D/3D matrix if they have two/three indices, **a hash table on the identifiers otherwise**.

- **The name** (11:00): Bellman invented the technique while working for the US military, which was not interested in “algorithmic stuff”, so he picked a name that sounded like planning (“programming” = deciding what to do) in a dynamic scenario: “**there is no dynamicity and it’s not programming at all**”. <sup>\[extra\]</sup> (Bellman was at the RAND Corporation, working for the US Air Force, in the 1950s.)

- **Top-down** (memoization: start from $n$, go down to the base cases, fill forward) vs **bottom-up** (fill the table from the base cases, no recursion): **“most of the time it’s better to go directly with bottom-up”**.

- **The method**: understand the problem; **fix the sub-problems**; **find how to combine their answers**, assuming recursion solves them “magically”; that is the recurrence; then the table (array: left to right; matrix: row by row from the top-left corner).

- Rod cutting: $R(0)=0$, $R(n)=\max_{\ell}\bigl(R(n-\ell)+p_\ell\bigr)$, “remove the last piece of any possible length and assume you know the optimal solution for the rest”; $\Theta(n^2)$. **The slide still writes $\ell\in[0,\dots,n]$** (and so do your notes): $\ell$ starts from 1.

# DAGs as a method (26:00–34:30)

> **Most (“actually all”) DP solutions can be translated into a shortest or longest path on a particular DAG**, computed in **$\Theta(|V|+|E|)$** (Dijkstra without heap, nodes in topological order). **“If you believe some problem can be solved with DP but you don’t know how, give a chance to this approach”**; **“in your checklist you must have this transformation”**. The first time it is not obvious; “most of the time you succeed”.

## Rod cutting as a DAG (the homework of L19)

- **A node for each position along the rod**, $0,1,\dots,n$ (“the beginning, after one meter, after two meters, …”).

- **An edge $i\to j$ for every $j>i$**: a complete DAG. **An edge is a cut**: from position $i$ you sell a piece of length $j-i$. **Weight $p_{j-i}$** (e.g. $2\to4$ weighs $p_2$).

- **Paths $0\to n$ $\leftrightarrow$ ways to cut the rod** (one-to-one); the sum of the weights is the revenue. Maximization $\Rightarrow$ **longest path**. (“If somebody asks the worst way to cut, take the shortest path.”)

- **“Do you need to implement something? No”**: the longest-path code already exists. <sup>\[extra\]</sup> Edges: $n(n+1)/2$, so $\Theta(n^2)$: the same computation as the DP of L19, seen as a graph (`l20::rod_dag`, checked against $R=[0,1,5,8,10,13,17,18,22]$).

<figure>
<img src="board/l20_rod_dag.jpg" />
<figcaption>Board, 35:00: <span class="math inline"><em>n</em> = 4</span>, all the edges <span class="math inline"><em>i</em> → <em>j</em></span>, weights <span class="math inline"><em>p</em><sub><em>j</em> − <em>i</em></sub></span> (e.g. <span class="math inline"><em>p</em><sub>3 − 0</sub></span>, <span class="math inline"><em>p</em><sub>4 − 2</sub></span>): longest path</figcaption>
</figure>

# Facebook Robber (35:30–54:20)

<div class="definition">

Houses in a row, house $i$ holds $r_i\ge0$ euros. **Rob as much as possible, but never two adjacent houses.** Example: $r=[2,7,9,3,1,5,8]$. (“Given for many years at Facebook code interviews”; a friend of the prof got it.)

</div>

The order of the robberies does not matter: **you choose a subset of houses with no two consecutive**.

## The DAG

- **A node per house**; **an edge $i\to j$ for every $j\ge i+2$** (consecutive houses cannot be on the same path).

- **Weights**: the edge $2\to4$ could carry 7 or 3. **Put on the edge the revenue of the house you reach.** **But then the first house of the path is not counted**, and “I don’t know where to start from”.

- **Fake source**: connected to every house, with the value of the house as weight; “all my paths must start from here”. **Fake destination**: reachable from every house with weight 0 — optional, but then the answer is “the longest path from the source to the destination”. **“A fake source or a fake destination is useful in so many problems that it’s better to think of it as a given approach.”** (A student proposed splitting each node in two: possible, but this is simpler.)

- **Longest path from source to destination**: **$\Theta(n^2)$ edges, $\Theta(n^2)$ time**.

<figure>
<img src="board/l20_robber_dag.jpg" />
<figcaption>Board, 49:40: fake source (left), the edges labelled with the value of the house reached, fake destination with 0; <span class="math inline"><em>Θ</em>(<em>n</em><sup>2</sup>)</span> time</figcaption>
</figure>

## Improving it: prune edges without looking at them

**“The running time is proportional to the number of edges. To improve it: decrease the number of edges.”**

- A student: **from each house keep only the edges to $i+2$ and $i+3$**.

- Why: **an edge $i\to k$ with $k\ge i+4$ is dominated by the valid path $i\to i+2\to k$**: same final weight $r_k$, plus $r_{i+2}$ in the middle, and **the revenues are positive**: the longer path is at least as good.

- **$\approx 2n$ edges: $\Theta(n)$ time.** **“We moved from quadratic to linear just by this observation.”** **“I’m much better at reasoning about DAGs than about recurrences; in particular it’s easier to find properties of the edges and decide which ones to remove.”**

- A student asked about **negative weights**: then a long edge may be better than the detour, and the prof was not sure what to do (“we have to think about this”). <sup>\[extra\]</sup> Here money is $\ge0$; with negative values a house is simply never robbed.

<figure>
<img src="board/l20_robber_pruned.jpg" />
<figcaption>Board, 54:20: the red edge is dominated by the blue path through <span class="math inline"><em>i</em> + 2</span>: cut it; <span class="math inline"><em>Θ</em>(<em>n</em>)</span> time</figcaption>
</figure>

<sup>\[extra\]</sup> The recurrence the DAG hides: $R(i)=\max\bigl(R(i-1),\,R(i-2)+r_i\bigr)$ (skip house $i$, or rob it and not $i-1$), $O(1)$ space. On the example: **20** $=2+9+1+8$. (`l20::robber`, all three versions against brute force.)

# Snakes and Ladders (54:40–57:40, exercise)

<div class="definition">

A board of squares $1..30$ and a die $1..6$. **A ladder moves you up, a snake down.** **Minimum number of throws to go from square 1 to square 30**, assuming you always get the number you want.

</div>

<figure>
<img src="board/l20_snakes.jpg" />
<figcaption>Board, 57:20: the board of the slide (green: ladders, red: snakes)</figcaption>
</figure>

**Given as an exercise** (“let’s move on and I give you this as an exercise”), as a “variant of the shortest path on a DAG”. To a student: **“you have to do something about cycles, … assume there is no cycle”**.

<sup>\[extra\]</sup> Reading the drawing: ladders $3\to22$, $5\to8$, $11\to26$, $20\to29$; snakes $27\to1$, $21\to9$, $17\to4$, $19\to7$ (it is the classic board of this example). **The snakes go back, so the graph of throws has cycles**: not a DAG. **But all edges cost 1 (one throw): a BFS gives the shortest path**, $\Theta(6n)$. Answer: **3 throws** ($1\xrightarrow{2}3\to22\xrightarrow{4}26\xrightarrow{4}30$). $\to$ E83.

# Minimum Cost Path (57:40–61:30)

<div class="definition">

A matrix $A$ ($n\times m$) of integers: **a path of minimum cost from the top-left to the bottom-right corner, moving only down or right**.

</div>

“A problem which becomes super easy once you know how to transform it into a DAG”: **each cell is a node**, **edges for the two possible moves** (right, down), weight = cost of the cell reached, **a fake source before the first cell**; shortest path from the fake source to the last cell. “Nothing more.”

<figure>
<img src="board/l20_min_cost_path.jpg" />
<figcaption>Board, 61:00: the matrix of the slide with the fake source (top left) and the first edges</figcaption>
</figure>

<sup>\[extra\]</sup> (Not computed in class.) The same as a recurrence: $M(i,j)=A[i][j]+\min\bigl(M(i-1,j),M(i,j-1)\bigr)$, first row and column with a single way in, $\Theta(nm)$. On $A=\bigl[\begin{smallmatrix}1&2&6&9\\0&0&3&1\\1&7&7&2\end{smallmatrix}\bigr]$: $M=\bigl[\begin{smallmatrix}1&3&9&18\\1&1&4&5\\2&8&11&7\end{smallmatrix}\bigr]$, **minimum cost 7**: $1\downarrow0\to0\to3\to1\downarrow2$. $\to$ E84.

**“If you know that DP is easier with DAGs, well, try it. Either to find a first solution, or to find a better solution, like in the Meta puzzle.”**

# Longest Common Subsequence (62:00–94:10)

“Now classic problems, **super classic ones, worth knowing**.”

<div class="definition">

A **substring** is made of consecutive symbols (a subarray of a string); a **subsequence** is an **ordered selection** of the symbols, not necessarily consecutive. Given $S_1$ ($|S_1|=n$) and $S_2$ ($|S_2|=m$), find **the length of a longest common subsequence** (“a” longest: there may be many, so we ask for the length).

</div>

Example: $S_1=\texttt{ABCBDAB}$, $S_2=\texttt{BDCABA}$: `BC` is a common subsequence; **$|\textsf{LCS}|=4$** (e.g. `BCBA`, `BDAB`, `BCAB`).

- **“Also this problem can be solved with a longest path on a DAG, because all of them can; but here it’s not convenient, and there exist ad hoc solutions. The solutions are more or less always the same: it’s a matter of doing exercises.”**

- Expected time: **$\Theta(nm)$**, which suggests **a table with $n$ rows and $m$ columns**.

## Sub-problems: prefixes

**All pairs of substrings: too many** (quadratic for each of the two). **“Usually in this kind of problem we fix a prefix”**: **$\textsf{LCS}(i,j)=$ length of the LCS of $S_1[1..i]$ and $S_2[1..j]$**. **The DP rule**: you may assume you already have the answer for *every* pair of prefixes except the one you are computing (shorter on one side and any on the other).

## Combine: the last two symbols $c_1=S_1[i]$, $c_2=S_2[j]$

- **Case \#1, $c_1=c_2$** (a match): **$\textsf{LCS}(i,j)=1+\textsf{LCS}(i-1,j-1)$**. “If you have a match, it doesn’t matter what the other sub-problems achieve: take it.” **Why not the max with $\textsf{LCS}(i-1,j)$ and $\textsf{LCS}(i,j-1)$?** **The best you can hope for after removing one symbol is a match of the other last symbol somewhere before: then it’s better to take the match immediately**, $1+$ the two shorter prefixes.

- **Case \#2, $c_1\ne c_2$**: one of the two last symbols is not in the LCS: **$\textsf{LCS}(i,j)=\max\bigl(\textsf{LCS}(i-1,j),\textsf{LCS}(i,j-1)\bigr)$**. (A student first proposed $\textsf{LCS}(i-1,j-1)$: **it loses the cases where one of the two symbols matches earlier**.)

<figure>
<img src="board/l20_lcs_combine.jpg" />
<figcaption>Board, 79:00: case #1 (match) and case #2 (no match, max of the two)</figcaption>
</figure>

> $$\textsf{LCS}[i,j]=\begin{cases}0 & \text{if } i=0 \text{ or } j=0\\ 1+\textsf{LCS}[i-1,j-1] & \text{if } S_1[i]=S_2[j]\\ \max\bigl(\textsf{LCS}[i,j-1],\ \textsf{LCS}[i-1,j]\bigr) & \text{otherwise}\end{cases}$$ **Base case: one of the two prefixes is empty.** Brackets instead of parentheses: fill the matrix **row by row from the top-left**. **Time $\Theta(nm)$, space $\Theta(nm)$.**

## The table (82:00–94:00)

<div class="center">

|             | $\emptyset$ |  B  |  D  |  C  |  A  |  B  |   A   |
|:-----------:|:-----------:|:---:|:---:|:---:|:---:|:---:|:-----:|
| $\emptyset$ |      0      |  0  |  0  |  0  |  0  |  0  |   0   |
|      A      |      0      |  0  |  0  |  0  |  1  |  1  |   1   |
|      B      |      0      |  1  |  1  |  1  |  1  |  2  |   2   |
|      C      |      0      |  1  |  1  |  2  |  2  |  2  |   2   |
|      B      |      0      |  1  |  1  |  2  |  2  |  3  |   3   |
|      D      |      0      |  1  |  2  |  2  |  2  |  3  |   3   |
|      A      |      0      |  1  |  2  |  2  |  3  |  3  |   4   |
|      B      |      0      |  1  |  2  |  2  |  3  |  4  | **4** |

</div>

<figure>
<img src="board/l20_lcs_table.jpg" />
<figcaption>Board, 94:00: the table filled with the arrows (where each value comes from)</figcaption>
</figure>

- **On a match take the diagonal**, and **not “left $+1$” or “up $+1$”**: **with a row of all A’s you would match the same symbol more than once** (84:00).

- Sometimes up/left gives the same value as the match (85:30): one of the cases excluded by the argument above; “only one line here is removing solutions”.

- Each entry needs **a value from the same row (before) or from the previous row**: smaller indices in at least one direction, i.e. sub-problems.

- **Don’t stop at the first match**: a later B in the row gives a bigger value (89:00): “at the end of the row you have bigger numbers”.

- **The answer is the last entry** (the two longest prefixes). **In other problems the answer is the max of the whole table, or of the last row or column.**

- **Reconstruction**: **label the decisions with arrows**, then **walk back from the answer**; ties = different optimal solutions. On the board: `BDAB`, and another one (the prof hesitated: “I don’t remember what I have said”). <sup>\[extra\]</sup> Going up on ties gives `BCBA` (`l20::lcs::one_lcs`). Only the length needs **two rows: $O(m)$ space** (E86).

# Your notes, checked against the recording

> `notes.md` matches the lecture (recap, rod cutting DAG, robber with fake source/destination and pruning to $2n$ edges, Snakes and Ladders, Minimum Cost Path, LCS with recurrence, table and $\Theta(nm)$). Two details: the rod-cutting recurrence with $\ell\in[0..n]$ copies the slip of the slide (it is $\ell\ge1$); in the robber, “if I can reach $k$ from $i$ passing by $j$ then it is surely better than going directly from $i$ to *$j$*”: it should be “directly from $i$ to $k$”. The LCS of your notes ends there; the knapsack is in `Lessons/L21/notes.md` (L21).

# Exercises

> **Course page (checked 08/12/2026): no row after 18/11/2026**, no DP notes, no DP exercises.
>
> **Spoken today**: Snakes and Ladders, given as an exercise (E83). The two problems of L19 were solved in class (E81, E82 in `Lessons/L19/practice`).
>
> **Still open, from earlier rows of this year’s table**: **Powerful Array** (CF 86D), mandatory, row of **16/11/2026**; **Nested Segments with segment trees**, mandatory, row of **26/10/2026**; **Nested Segments** (CF 652D), mandatory, row of **21/10/2026**; **Update the Array** (SPOJ UPDATEIT), mandatory, row of **19/10/2026**.
>
> **Practice L20**: E83 Snakes and Ladders, E84 Minimum Cost Path with the path, E85 LCS with one subsequence, E86 LCS length in two rows.

# Next time

“Next lecture on Monday”: **0/1 knapsack, subset sum (a variant), fractional knapsack (“quite interesting”), a puzzle, and other classic problems including the longest increasing subsequence**. “If we finish dynamic programming soon enough, we will go on with greedy algorithms” (Wednesday).
