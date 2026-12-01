# **CPC — Lecture 17** Static RMQ, the end: trees in $2n$ bits (BP, LOUDS, 2 bits per node) $\cdot$ tabulating small blocks $\cdot$ **Cartesian tree, RMQ $=$ LCA** $\cdot$ colored range queries (statement)

> **Sources.** Recording `L_17.MP4` (file metadata: recorded **23/11/2026**; 99 min, complete) and its automatic transcript `L17_transcript.txt` (not revised; parts are garbled, I say so where it matters); the prof’s board (`board/l17_*.jpg`); **your notes** `notes.md`, taken in class (checked against the recording: see the box in §<a href="#sec:yournotes" data-reference-type="ref" data-reference="sec:yournotes">8</a>); **the prof’s new 2026 notes** <https://pages.di.unipi.it/rossano/blog/2026/rmq/> (published after L16; the course page links them from the row of 18/11/2026). They cover L16 + L17 + the colored range queries of the next lecture; their figures are in `figs_prof/`. Everything marked <sup>\[extra\]</sup> is mine.
>
> Code: `Lessons/L17/src` (`cargo test -p l17`): `prof_blog` = the prof’s Rust code **verbatim** from the notes (sparse table, distinct colors), tested on every number of the page; `trees` (BP, LOUDS, 2 bits per node), `cartesian`, `block_rmq` (Solution \#4 complete), `blocks3`; benchmark `cargo run -p l17 --release --bin bench_rmq`. `prof/distinct.py`: the prof’s Python code from the board (runnable). Exercises: `Lessons/L17/practice`, E69–E72.
>
> **Highlights:** **general / to remember** **good: works, efficient, correct** **bad: pitfalls, wrong ideas, costs** **definitions and key results**

> **Where we are.** L16 (18/11) did Solutions \#1–#3 for static RMQ and stopped inside the digression on how to store a tree in $2n$ bits (heading “Cartesian tree” already on the board). This lecture **closes RMQ**: recap (0–16 min), succinct trees (16–51), why small blocks can be tabulated (51–75), Cartesian tree and $\textsf{RMQ}=\textsf{LCA}$ (75–96), the final bound (96–98), and only the *statement* of the colored range query problem, “an application of RMQ we see next time” (98–99).

# Announcements (0:00–1:20)

- The prof revised the notes and says **these are new notes**: **read them and send feedback** if something is wrong or not clear enough — also while preparing the exam, “to help other students”.

- **All the notes will be published by the end of the course**; “nothing is missing apart from the two pointers trick” (probably not worth a note).

- **Next lectures: dynamic programming, greedy algorithms, maybe graph algorithms.** “This lecture we conclude the topic; next lecture probably we move on with dynamic programming” (but see §<a href="#sec:colored" data-reference-type="ref" data-reference="sec:colored">6</a>: the colored range queries come first).

# Recap: static RMQ, Solutions \#1–#3 (1:20–15:40)

<div class="definition">

The array $A[0,n-1]$ is fixed. **$\textsf{RMQ}(i,j)$ returns the *position* of the minimum of $A[i..j]$**, the **leftmost** one on ties.

</div>

- **Position, not value**: from the position you get the value, not vice versa. And it allows something surprising: **after the preprocessing you can throw $A$ away**; the best structures use **$2n$ bits $+$ something very small**, for any array, “no matter how big the elements are” — less than $A$ itself.

- **\#1** (checklist: **“can I store all the answers?”**): table of all $\Theta(n^2)$ answers, $O(1)$ time.

- **\#2 sparse table**: the min of $[i,j]$ is the min of two *overlapping* ranges $\Rightarrow$ store, for every $i$, the answers of the ranges of length $2^k$ starting at $i$: **$\Theta(n\log n)$ space, two lookups**. **“Used a lot in competitive programming”: $n\log n$ is usually enough to pass.**

- **\#3 two levels** (“using two levels in a data structure happens often”): blocks of $\log n$, $A'$ with the block minima ($|A'|=n/\log n$), sparse table on $A'$ $\to$ $\Theta(n)$ space; a query = aligned middle part in $O(1)$ + two border parts scanned in $O(\log n)$. “Sparse table on top of a sparse array.”

![image](figs_prof/rmq_blocks.png)

*Prof notes: blocks of 3 on $A=[5,2,7,3,8,1,6,4]$, $A'=[1,5,7]$ and the three parts of <span class="sans-serif">rmq</span>$(2,6)$*

## The experiment the prof proposed (14:10)

**“If you have time — or tokens — try this solution against the previous one. Which one is faster?”** His guess: **maybe \#3, because it uses less memory and the scans of the border blocks are cheap on a modern CPU**, even if the complexity says $\log n$. “In Rust, of course.”

<sup>\[extra\]</sup> I ran it (`bench_rmq`, cloud machine, random queries, so most queries are long):

<div class="center">

|                                |            |          |            |          |
|:-------------------------------|-----------:|---------:|-----------:|---------:|
|                                | $n=2^{22}$ |          | $n=2^{16}$ |          |
|                                |      build | ns/query |      build | ns/query |
| \#2 sparse table (prof’s code) |      2.6 s |   **64** |      14 ms |   **17** |
| \#3 blocks of $\log n$         |  **67 ms** |      195 | **0.8 ms** |       61 |
| \#4 tables per shape (mine)    |     197 ms |       77 |     2.3 ms |       17 |

</div>

**Here the guess does not hold for the queries**: \#3 is about $3\times$ slower (two scans of $\sim$<!-- -->22 elements cost more than two cache misses), but **it builds $40\times$ faster and uses $\sim\log n$ times less memory**; the sparse table of the prof (a `Vec<Vec<usize>>`, one allocation per position) is slow to build. With short queries or many more queries than $n$ the picture can change: try it.

# Storing the shape of a tree in $2n$ bits (15:40–51:10)

Back to the digression of L16. **An arbitrary binary tree** (not complete: for a complete tree the shape costs nothing, the number of nodes is enough). **How many bits do we need?** Last time: **two bits per node**. “There are at least three ways”: **1) BP**, **2) LOUDS**, **3) DFUDS** (the prof could not remember the names at first; he checked them at 29:40–30:30). **DFUDS was only named.**

![image](board/l17_bp_louds.jpg)

*Board, 34:00: the tree with its parentheses (red) and the LOUDS degrees next to the nodes; top right “1) BP 2) LOUDS 3) DFUDS”*

## BP — balanced parentheses (17:50–29:30)

**Visit the tree: open a parenthesis when you enter a node (pre-order), close it when you come back (post-order).** They are balanced; **2 parentheses per node, 1 bit each: $2n$ bits**.

- **A subtree is a substring**: the substring between the open and the close parenthesis of the node.

- With two primitives, **<span class="sans-serif">findopen</span>/<span class="sans-serif">findclose</span>** (given a node, its open / matching close parenthesis, **in constant time**), many operations come for free:

  - **subtree size** $=(\textsf{findclose}-\textsf{findopen}+1)/2$ (**the transcript says “divided by three”: a slip, it is by two**);

  - **first child**: look at $\textsf{findopen}+1$: **“)” $\Rightarrow$ the node is a leaf; “(” $\Rightarrow$ that is the first child**;

  - **next child** = right sibling of the current child: look at $\textsf{findclose}(\text{child})+1$: **“(” $\Rightarrow$ the next child, “)” $\Rightarrow$ it was the last child**.

- <span class="sans-serif">findclose</span> in $O(1)$: “a little bit difficult but doable”, **group the bits into blocks, store some information for each block, plus precomputed tables** — “and it is also practical”. Not explained.

- **BP describes an ordered tree, not a binary one: with a single child you cannot say if it is left or right** (26:40). Fix: **three symbols, “)”, “(<sub>L</sub>”, “(<sub>R</sub>”** (left/right child of my parent); the root needs no label.

![image](figs_prof/rmq_bp_lr.png)

*Prof notes: a single left child and a single right child give the same BP, the labels distinguish them*

## LOUDS — degrees in unary, level by level (30:35–37:20)

**For each node, in level order (level by level, left to right), write its degree in unary**: **$1=$ degree 0, $01=$ degree 1, $001=$ degree 2**, … For the tree on the board:

<div class="center">

**`001 001 01 01 1 1 1`**

</div>

**Why $2n$ bits** (32:20, the question left open in L16): **each node writes one 1** (the end of its unary code) and **each node except the root causes one 0** (in the code of its parent): $n$ ones $+$ $(n-1)$ zeros $=2n-1$ bits.

**Decoding** (35:00, “without looking at the tree”): read a code, **create the node in the first empty spot** (the first edge still without a node), and add as many edges below it as its zeros. **LOUDS does not distinguish left and right either** (37:00).

<sup>\[extra\]</sup> `l17::trees`: `louds_encode/decode` and `bp_encode/decode`, tested on this tree (`0010010101111`) and on random trees; practice E69.

## Two bits per node for binary trees (37:20–42:00)

For a *binary* tree each node is in one of **four cases: leaf, only left, only right, both**: **2 bits per node, and left/right is preserved**. The prof first assigned arbitrary codes; a student proposed the readable one, adopted: **11 both, 10 only left, 01 only right, 00 leaf** (one bit per child: present or not). Level by level, the board tree becomes **`11 11 10 10 00 00 00`** (“I’m just inventing this part now, because it is needed later on”).

![image](board/l17_two_bits.jpg)

*Board, 46:00: the 2-bit codes (right column), $|C|=2^{2n}+\ldots$, the “dense” class $|C_D|$, and $|B(n)|=2^n$*

## Digression: lower bounds by counting (42:30–51:00)

A student asked whether dense trees could be stored in less. The general method:

> **Fix a class of objects, count how many objects of a given size it has: $\log_2|\text{class}|$ bits is the theoretical minimum** to represent any of them.

- Trees with $n$ nodes: about **$2^{2n}$** $\Rightarrow$ **$2n$ bits** ($\pm$ lower order terms). (“I don’t remember the Catalan number” <sup>\[extra\]</sup> $C_n\approx 4^n/n^{3/2}$, see L16.)

- Binary strings of length $n$: $2^n$ $\Rightarrow$ $n$ bits; **anything shorter must fail on some input**.

- With a parameter, e.g. binary strings of length $n$ with $z$ zeros: $\binom{n}{z}$ objects, **$\log\binom nz\approx z\log\frac nz+1.44\,z$ bits** — **the lower bound for posting lists / increasing sequences** (store the positions of the rarer bit). For sparse vectors this is much less than $n$. **Same for trees: if you restrict the class (for example dense trees), count it again and you may need much less.**

“This part about succinct and compressed data structures is very interesting: if you want to go more in detail, contact me.”

# Solution \#4: tabulate the blocks (51:50–75:00)

**Start from Solution \#3**: we only need **RMQ inside a block in constant time** (the prefix/suffix scans are the only $\log n$ part). Plan, kept **abstract on purpose** (“this does not depend on the particular problem”):

1.  **transform each block of $x$ numbers into a tree of $x$ nodes**, such that an RMQ in the block becomes a query **that depends only on the structure of the tree** (no values stored, otherwise the bits grow);

2.  the tree takes **$2x$ bits** $\Rightarrow$ **at most $2^{2x}$ possible trees**, whatever the transformation and the query are;

3.  if there are few trees, **tabulate all the answers of all the queries for all the possible trees**.

**Shrinking the blocks is free** (54:30): blocks of $\frac12\log n$ or $\frac14\log n$ give $2\times$ or $4\times$ more blocks, **still $\Theta(n)$ space** (a constant factor).

<div class="center">

| block size $x$  | bits per tree $2x$ | possible trees $2^{2x}$           |
|:----------------|:-------------------|:----------------------------------|
| $\log n$        | $2\log n$          | **$n^2$** — “not a good choice”   |
| $\frac12\log n$ | $\log n$           | $n$                               |
| $\frac14\log n$ | $\frac12\log n$    | **$\sqrt n$** $\to$ “use a table” |

</div>

![image](board/l17_blocks_trees.jpg)

*Board, 66:20: “block of $x=\log n$ numbers $\to$ a tree of $x=\log n$ nodes, i.e. $2x$ bits”, $x'=\frac12\log n\to n$, $x'=\frac14\log n\to\sqrt n$ possible trees $\to$ use a table*

**The table** (63:30): one row per possible tree — **simply all binary strings of length $2x$** (`000…00`, `000…01`, …; some are not valid trees, who cares) — and for each one **the answers of all the $\binom{x}{2}+x=O(x^2)$ queries** $(1,1)\to\cdot$, $(1,2)\to\cdot$, … (“I don’t even know what the answers are: I just tabulate them”). **Size $\sqrt n\cdot(\frac 14\log n)^2=o(n)$.**

![image](board/l17_table.jpg)

*Board, 65:00: the table, $(\frac14\log n)^2$ answers per tree: `000…00`, $(1,1)\to A$, $(1,2)\to A$, …*

- **Why stop at $\frac14$?** (70:10) $\frac18\log n$ gives $n^{1/4}$ trees: **just a smaller table, nothing gained**; **once the table is small enough, stop**. In real life $\log n\approx 32$, the block is 8: **$2^{16}$ trees with 8 nodes, a table of $\sim$<!-- -->65 thousand rows**: fine.

- **The trick is universal**: whenever the objects you must answer for are small binary strings (8 or 16 bits), **tabulate** — as for the most significant bit in L16.

<sup>\[extra\]</sup> `l17::block_rmq::BlockRmq`: the whole Solution \#4 (block size $\max(1,\lfloor\frac14\log n\rfloor)$, shape code of the Cartesian tree in $2b$ bits, one table per shape *that occurs*, sparse table on the blocks); on $2^{16}$ random values only 14 shapes $=C_4$ appear. Practice E71.

# The Cartesian tree: $\textsf{RMQ}=\textsf{LCA}$ (75:00–96:30)

<div class="definition">

A binary tree built recursively on an array: **the root is the leftmost occurrence of the minimum**; **the left subtree is the Cartesian tree of the subarray on its left, the right subtree that of the subarray on its right**.

</div>

**Board example** $A=[2,1,1,3,2,2,1,2]$ (your notes have the same steps): root = position 1 (the first 1); left: $[2]$ (position 0), stop; right: $[1,3,2,2,1,2]$ $\to$ position 2 (“the leftmost: no way of choice”), with nothing on its left; on its right $[3,2,2,1,2]$ $\to$ position 6; its left $[3,2,2]$ $\to$ position 4 with children 3 and 5; its right $[2]$ $\to$ position 7.

![image](board/l17_cartesian.jpg)

*Board, 95:20: the Cartesian tree of $A$ (node labels = values, written only to follow) and the query <span class="sans-serif">RMQ</span>$(3,7)$*

- **Values and positions are not stored**: **the position is implicit in the structure** (in-order: a node’s position = number of nodes before it in symmetric order; “position 6 because the left subtree has 3 nodes: $5+1$”). **This is exactly what we need: the answer depends only on the shape.**

- **The query** (83:00, found with the students): **$\textsf{RMQ}(i,j)=$ the lowest common ancestor of $i$ and $j$**. On the board: <span class="sans-serif">RMQ</span>$(3,7)$ = LCA = position 6 (value 1).

**Proof** (86:30–94:30). Follow the recursive construction. **As long as the selected minimum is outside $[i,j]$, positions $i$ and $j$ stay in the same subarray**, and every selected node is a common ancestor of both. **The first time the selected element is inside $[i,j]$, the two positions are split** into different subarrays: that node is the *last* common ancestor, i.e. the LCA. It was selected as **the minimum of a subarray that contains $[i,j]$, so it is also the minimum of $[i,j]$** (“if it is the minimum in a bigger array, it is the minimum in the smaller one”). $\square$

![image](figs_prof/rmq_cartesian.png)

*Prof notes: the Cartesian tree of $[5,2,7,3,8,1,6,4]$; $\textsf{LCA}(2,6)=5=\textsf{rmq}(2,6)$*

<sup>\[extra\]</sup> In this argument ties work because the root is the *leftmost* minimum: `l17::cartesian` builds it recursively (as defined) and with a stack in $\Theta(n)$ (popping only *strictly* larger elements), and checks RMQ $=$ LCA on all ranges of random arrays with many repeated values. Practice E70.

## Putting it together (94:40–98:30)

- For each block: its Cartesian tree, **stored in 2 bits per node**; for each possible tree and each pair of positions, **tabulate the position of the LCA**. A query inside a block = one table access. (“Depending on the representation, LCA can also be computed directly on it, which is even more succinct.”)

- **Result: $O(1)$ time, $\Theta(n)$ space** (blocks $+$ sparse table on $A'$ $+$ one small tree per block $+$ the table).

- **$\Theta(n)$ words are $\Theta(n\log n)$ bits**: **the known optimum is $2n+o(n)$ bits**, “using something a little bit different” — “in the notes I give you a reference to the paper” (Fischer and Heun, SIAM J. Computing 2011). Not explained: out of scope.

- **The message: tabulate the answers when the size of the problem is small enough. It works in many, many cases in practice.**

# Colored range queries: only the statement (98:30–99:20)

<div class="definition">

Given an array $A[0,n-1]$ of colors (integers $\le n$), answer $\textsf{Distinct}(i,j)$: **report all the distinct colors in $A[i..j]$ in time proportional to $k$ = their number**.

</div>

![image](board/l17_colored.jpg)

*Board, 99:00: the statement and the example $A=[2,1,1,2,2,2,1,3]$, <span class="sans-serif">Distinct</span>$(3,6)=\{2,1\}$*

**“A possible application of RMQ, we do it next time.”** **“If you want, think about it: for example solving it with a segment tree is something you may exercise with.”** **“Next lecture we will see a super elegant solution using range minimum query. Very clever.”** $\to$ practice **E72** (the segment tree of sets).

> **Spoiler alert.** The solution is already in the prof’s notes (section “RMQ as a building block”) and its Python code was visible on the board pages during the lecture (top of the screen around 43–50 min), *not explained*. It is in `prof/distinct.py` (verbatim, plus my helpers to run it) and in `l17::prof_blog` (the Rust version of the notes). If you want to think about it first, don’t open them yet.

# The prof’s 2026 notes vs the lecture <sup>\[extra\]</sup>

The notes (blog `2026/rmq`) follow the same path; **differences to keep in mind**:

- running example $A=[5,2,7,3,8,1,6,4]$ and <span class="sans-serif">rmq</span>$(2,6)=5$ for every solution (at the lecture: $[2,1,1,3,2,2,1,2]$ for the Cartesian tree);

- the notes code a binary tree with the *labelled* parentheses “(”, “(<sub>L</sub>”, “(<sub>R</sub>”, “)”: **4 bits per node, so blocks of $\frac 18\log n$** to get $\sqrt n$ shapes; they remark that 2 bits per node (“(”, left subtree, “)”, right subtree) allow $\frac14\log n$, **as in Fischer–Heun** — the lecture used the 2-bit level-order code;

- the notes count the table space in bits: $O(\sqrt n\log^2 n\log\log n)=o(n)$; preprocessing $\Theta(n)$ (shapes filled by brute force in $O(\sqrt n\,b^2)$);

- LOUDS, DFUDS and the counting lower bounds are *not* in the notes; Sadakane’s $4n+o(n)$ bits solution is mentioned.

![image](figs_prof/rmq_shapes.png)

*Prof notes: $[3,1,2]$ and $[9,4,7]$ have the same shape, hence the same answers; $[2,1]$ and $[1,2]$ differ only in the labels*

<sup>\[extra\]</sup> I checked the code and *all* the numbers of the page (tables, $T[2][2]=5$, the 21 entries, $A'=[1,5,7]$, $P=[-1,-1,1,0,3,4,2,-1]$, <span class="sans-serif">distinct</span>$(3,6)$, the codes of the shapes): **no error found**. `l17::prof_blog` has the code verbatim with these tests.

# Your notes, checked against the recording

> Your `notes.md` match the lecture (BP, labels L/R, LOUDS `001 001 01 01 1 1 1`, the 2-bit code `11 11 10 10 00 00 00`, the block sizes, the Cartesian tree on $[2,1,1,3,2,2,1,2]$, RMQ $=$ LCA). Three points to fix:
>
> 1.  **“a table ($\sqrt n\cdot\sqrt n=n$)”**: the table has $\sqrt n$ rows of $(\frac14\log n)^2$ answers, i.e. **$O(\sqrt n\log^2 n)=o(n)$**, not $n$.
>
> 2.  **“The tree in each node stores the min value of the related subtree”**: **nothing is stored in the nodes** — *by construction* each node is the minimum of its subtree, and positions/values are implicit (the answer depends only on the shape).
>
> 3.  “\#4 … $\theta(1),\theta(n)$”: right, but **in words**; $2n+o(n)$ *bits* is the (unexplained) optimum.
>
> The first line of your notes (“recheck for notes on RMQ on Teams”): the notes are on the blog, linked above.

# Exercises

> **Course page (checked 24/11/2026): no row for 23/11/2026.** The row of **18/11/2026** (Static RMQ: sparse table, blocks, Cartesian trees; colored range queries) now links the new notes, optional reading “Static RMQ in $2n+o(n)$ bits” (Fischer–Heun), **no exercises**.
>
> **Spoken today**: the speed experiment \#2 vs \#3 (done above, `bench_rmq`); think about colored range queries, e.g. with a segment tree (E72).
>
> **Still open, from earlier rows of this year’s table** (as the page shows them on 24/11): **Powerful Array** (CF 86D) and **Tree and Queries** (CF 375D), mandatory in the row of **16/11/2026**; *Circular RMQ* (CF 52C), optional in the row of 02/11/2026; **Nested Segments with segment trees**, mandatory in the row of **26/10/2026**; **Nested Segments** (CF 652D), mandatory in the row of **21/10/2026**; **Update the Array** (SPOJ UPDATEIT), mandatory in the row of **19/10/2026**.
>
> **Practice L17**: E69 LOUDS encode/decode, E70 Cartesian tree with a stack, E71 Solution \#4 with tables per shape, E72 distinct colors with a segment tree of sets.

# Next time

**The colored range query problem solved with RMQ** (“super elegant”); then dynamic programming, greedy algorithms, maybe graph algorithms.
