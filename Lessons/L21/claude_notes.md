# **CPC — Lecture 21** <span style="color: warn">(provisional)</span> **Dynamic programming** (3): **0/1 knapsack** $\cdot$ subset sum $\cdot$ coin change $\cdot$ fractional knapsack (greedy) $\cdot$ pairs of coins (statement)

> **Provisional: recording not available yet.** Written from **your notes** `Lessons/L21/notes.md` (taken in class: they are the main source) and from the **examples of the prof’s slides** (`Lessons/L20/dp_template.pdf`, pp. 20–27: the blank deck he writes on). Everything **not in your notes** is marked <sup>\[not in your notes\]</sup> (numbers of the examples, tables, proofs); what I added on my own is <sup>\[extra\]</sup>. When the recording comes out, this lecture will be redone on it.

> **Code**: `Lessons/L21/src` (`cargo test -p l21`): `knapsack` (table, chosen items, one row), `subset_sum` (exists, how many, all), `coin_change`, `fractional`, `pairs` (brute force only). No practice exercises while the lecture is provisional (they come with the recording).
>
> **Highlights:** **general / to remember** **good: works, efficient, correct** **bad: pitfalls, wrong ideas, costs** **definitions and key results**

> **Where we are.** L20 (02/12) ended LCS and announced “knapsack, subset sum, fractional knapsack, a puzzle, LIS”. Your notes of 07/12 cover: 0/1 knapsack, subset sum, coin change, fractional knapsack, and the *statement* of Pairs of Coins (the puzzle), which is where they stop. The slides continue with three solutions of Pairs of Coins, then LIS, Longest Bitonic Subsequence, Erdős–Szekeres, Largest Independent Set on trees.

# 0/1 knapsack

<div class="definition">

$n$ items and a capacity $C$; item $i$ has value $v_i$ and weight $w_i$. **Select a subset of items that maximizes the total value, with total weight at most $C$**. **0/1**: each item is taken or not — no fractions, no item twice. A maximization with a constraint.

</div>

Example of the slide<sup>\[not in your notes\]</sup>: $C=7$, items $(w,v)=(1,1),(3,4),(4,5),(5,7)$. Your notes compare two candidates: items 1+4 (weight 6, value 8) and **items 2+3 (weight 7, value 9)**: **best value 9**.

- **NP-hard** (NP-complete in the decision version). **Pseudo-polynomial** solution: polynomial in $n$ and in the *value* of $C$ — fine when the weights are integers and $C$ is small with respect to $n$. Time **$\Theta(nC)$** (or $\Theta(nW)$, $W=\sum w_i$).

- <sup>\[extra\]</sup> Why it is not polynomial: $C$ is written with $\log C$ bits, so $\Theta(nC)$ is exponential in the input size.

## Finding the sub-problems (as in your notes)

1.  **Only a smaller capacity $C'$**, as in rod cutting: try $C'=C-w_i$ for every $i$ and add $v_i$. **It does not work: nothing prevents taking the same item more than once.**

2.  Keep, for every capacity, a bit vector of the chosen items: **one per possible solution, $C\cdot 2^n$: exponential**.

3.  **Restrict also the items to a prefix**: the items are ordered, and the sub-problem says **which items are allowed** (the first $i$). Then for item $i$ there are only two choices.

> **$K(i,j)=$ best value with the first $i$ items and capacity $j$**. Do we take item $i$? $$K(i,j)=\begin{cases}0 & i=0 \text{ or } j=0\\ K(i-1,j) & w_i>j \quad\text{(it does not fit)}\\ \max\bigl(K(i-1,j),\ K(i-1,j-w_i)+v_i\bigr) & \text{otherwise}\end{cases}$$ **Not taken**: the optimum without $i$, same capacity. **Taken**: $v_i$ plus the optimum of the first $i-1$ items with the remaining capacity $j-w_i$ — **row $i-1$**: that is what forbids taking $i$ twice. **$\Theta(nC)$** time and space.

## Bottom-up: items on the rows, capacities on the columns

“Look at the cell above, or at the cell above shifted left by $w_i$, plus $v_i$” (your notes say “$v_i$ positions”: **the shift is $w_i$**, the weight).

<div class="center">

|    $K$     |  0  |  1  |  2  |  3  |  4  |  5  |  6  |   7   |
|:----------:|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:-----:|
|     0      |  0  |  0  |  0  |  0  |  0  |  0  |  0  |   0   |
| 1  $(1,1)$ |  0  |  1  |  1  |  1  |  1  |  1  |  1  |   1   |
| 2  $(3,4)$ |  0  |  1  |  1  |  4  |  5  |  5  |  5  |   5   |
| 3  $(4,5)$ |  0  |  1  |  1  |  4  |  5  |  6  |  6  |   9   |
| 4  $(5,7)$ |  0  |  1  |  1  |  4  |  5  |  7  |  8  | **9** |

<sup>\[not in your notes\]</sup>

</div>

- $K(3,7)=\max(K(2,7),\,K(2,3)+5)=\max(5,9)=9$; $K(4,7)=\max(9,\,K(3,2)+7)=\max(9,8)=9$.

- <sup>\[extra\]</sup> **Which items**: walk back from $K(n,C)$: if $K(i,j)\ne K(i-1,j)$ item $i$ was taken, $j\mathrel{-}=w_i$. Here: items 3 and 2.

- <sup>\[extra\]</sup> **One row**: iterate the capacities **from right to left**, so that $K[j-w_i]$ still belongs to the previous row; left to right you would reuse item $i$ (that is the unbounded knapsack — and coin change, §<a href="#sec:coins" data-reference-type="ref" data-reference="sec:coins">3</a>).

# Subset sum: same table, booleans

<div class="definition">

A set $S$ of positive integers and a target $V$: **is there a subset of $S$ with sum $V$?**

</div>

$$M(i,v')=M(i-1,v')\ \textbf{or}\ M(i-1,v'-s_i)\quad(\text{the second only if } v'\ge s_i),\qquad M(0,0)=\text{true},\ M(0,v'>0)=\text{false}.$$ **First $i$ numbers, target $v'$**; a boolean table, $\Theta(nV)$. Example of the slide<sup>\[not in your notes\]</sup>: $S=\{3,2,5,1\}$, $V=6$: **yes** ($3+2+1$ and $5+1$).

- Extra questions on the slide<sup>\[not in your notes\]</sup>: **how many subsets sum to $V$?** <sup>\[extra\]</sup> The same table with $+$ instead of **or** (here 2). **Return all the subsets**: <sup>\[extra\]</sup> walk back from $M(n,V)$ and branch every time both choices lead to true.

# Coin change: count, and every coin can be used many times

<div class="definition">

Coin values $c_1,\dots,c_n$: **count the ways to make the change for $k$ euros**; **each coin can be taken any number of times**. Example of the slide<sup>\[not in your notes\]</sup>: coins $1,2,5,10$, $k=10$.

</div>

Your notes: “to include an item more than once, look at the sub-problems in which the item is already considered, i.e. those **in the same row**”. So: $$M(i,k)=M(i-1,k)+M(i,k-c_i)\qquad M(i,0)=1,\ M(0,k>0)=0.$$ **The formula in your notes, $M(i-1,k)+M(i-1,k-c_i)$, uses the previous row**: that counts the subsets with each coin at most once (subset sum counted: with $1,2,5,10$ and $k=10$ it gives 1, only $\{10\}$). <sup>\[extra\]</sup> With the same row: **11 ways**. Rows of the table: coins $\{1\}$: all 1; $\{1,2\}$: $1,1,2,2,3,3,4,4,5,5,6$; $\{1,2,5\}$: $\dots,10$; $\{1,2,5,10\}$: **11**. <sup>\[extra\]</sup> It counts multisets ($1+2$ and $2+1$ are the same way), because the coins are considered in a fixed order.

# Fractional knapsack: greedy

<div class="definition">

As 0/1 knapsack, but **a fraction $0\le f\le 1$ of an item can be taken**: weight $w_i f$, value $v_i f$.

</div>

- **Greedy on the ratio $v_i/w_i$** (value per unit of weight): take the items in decreasing ratio, **all of them whole except the last one, of which you take the fraction that fits**.

- **Its value approximates the 0/1 variant** (your notes). <sup>\[extra\]</sup> It is an *upper bound* for 0/1 with the same data (the 0/1 solutions are fractional solutions with $f\in\{0,1\}$).

- Example<sup>\[not in your notes\]</sup>: ratios $1,\ 1.33,\ 1.25,\ 1.4$: item 4 whole (weight 5, value 7), then $2/3$ of item 2 (weight 2, value $8/3$): **$9.67\ge 9$**. <sup>\[extra\]</sup> Time $\Theta(n\log n)$ for the sorting.

- <sup>\[extra\]</sup> Why greedy is right here (exchange argument): if an optimal solution leaves capacity to an item with a lower ratio while a higher-ratio item is not fully taken, moving that weight to the better item does not decrease the value. **For 0/1 the greedy is wrong**: here it would take item 4 and then only item 1 (weight 6, value 8 $<9$).

# Pairs of coins (statement only)

<div class="definition">

$n$ pairs of coins $(c_{1,i},c_{2,i})$ with a value each: **select $k$ coins that maximize the total value, but $c_{2,i}$ can be selected only if $c_{1,i}$ is selected**.

</div>

Example of the slide<sup>\[not in your notes\]</sup>: $c_1=(10,1,3)$, $c_2=(1,20,3)$; the slide asks $k=1,2,3$. <sup>\[extra\]</sup> Brute force (`l21::pairs`): $k=1$: 10; $k=2$: **21** ($1+20$: taking the 20 forces the 1, and it beats $10+3$); $k=3$: 31. **Your notes stop at the statement**; the slides have three solutions (#1, \#2 with a table “pairs $i$ $\times$ coins selected $j$”, \#3), probably for the next lecture.

# Exercises

> **Course page (checked 08/12/2026): no row after 18/11/2026**, no DP notes. **Practice**: none yet (provisional lecture); E87 onwards will be added with the recording.
