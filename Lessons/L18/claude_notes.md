# **CPC — Lecture 18** RMQ as a building block: **colored range queries in $\Theta(k)$** (previous occurrences $+$ recursive RMQ $=$ the Cartesian tree of a subarray, built on the fly) $\cdot$ course plan, Hands-On 3 $=$ feedback on the notes $\cdot$ jumps between inversions (set up)

> **Sources.** Recording `L_18.MP4` (file metadata: recorded **25/11/2026**; 86 min, complete) and its automatic transcript `L18_transcript.txt` (not revised; garbled in places, I say so where it matters); the prof’s board (`board/l18_*.jpg`); **the prof’s 2026 notes** <https://pages.di.unipi.it/rossano/blog/2026/rmq/>, sections “RMQ as a Building Block: Colored Range Queries” and “The Cartesian Tree as a Lens: Jumps between Inversions” (the second one was added for this lecture, he says so at 56:30); their figures are in `figs_prof/`. **No notes of yours** for this lecture (`notes.md` is missing). Everything marked <sup>\[extra\]</sup> is mine.
>
> Code: `Lessons/L18/src` (`cargo test -p l18`): `prof_blog` = the prof’s Rust code **verbatim** from the notes (sparse table, `distinct`, `group_max`), tested on every number of the page; `colored` (brute force, the segment tree of sets, the recursive RMQ with a call counter); `jumps` (brute force on the inversion graph, the idea left open in class and why it is not enough yet). Exercises: `Lessons/L18/practice`, E74–E77.
>
> **Highlights:** **general / to remember** **good: works, efficient, correct** **bad: pitfalls, wrong ideas, costs** **definitions and key results**

> **Where we are.** L17 (23/11) closed static RMQ ($O(1)$ time, $\Theta(n)$ space with the Cartesian tree) and stated the colored range query problem, “solved next time with RMQ”. This lecture: recap (0–9 min), **colored range queries** (9–55: Mo, segment tree, then the $\Theta(k)$ solution), **course plan and announcements** (55–63), and the **jumps between inversions** problem (63–86), **left open**: “you have time until next Monday”. **L19 (30/11) did not come back to it**: it started dynamic programming. Its solution is in the notes (§<a href="#sec:jumpsol" data-reference-type="ref" data-reference="sec:jumpsol">4.2</a>).

# Recap: Cartesian tree, RMQ $=$ LCA, Solution \#4 (0:00–9:10)

- **Cartesian tree**: the root is the minimum of the whole array (**the first occurrence on ties**), then recursively on the left part and on the right part. With the maximum you answer range *maximum* queries.

- **$\textsf{RMQ}(i,j)=\textsf{LCA}(i,j)$.** Proof (as in L17): while the selected minimum is outside $[i,j]$, $i$ and $j$ stay in the same subarray; the first selected element inside $[i,j]$ separates them, so it is their LCA, and it is the minimum of a subarray containing $[i,j]$, hence of $[i,j]$. The other ancestors were selected while $i,j$ were together, but outside the range.

- Solution \#4: blocks of $\frac14\log n$, 2 bits per node $\Rightarrow$ strings of $\frac12\log n$ bits $\Rightarrow$ $\sqrt n$ possible strings, one table row each: **sublinear extra space, one table access per block**.

- **“It is not crucial how we encode the tree”**: any encoding works, as long as **distinct shapes get distinct strings** and from the string and two positions we can store the answer.

- $2n+o(n)$ bits are possible, “a bit more involved, it requires more knowledge about succinct data structures”.

# Colored range queries (9:15–55:30)

<div class="definition">

$A[0,n-1]$ is a static array of **colors**: integers $\le n$. **$\textsf{Distinct}(i,j)$ reports all the distinct colors in $A[i..j]$**, in time proportional to their number $k$ (**output-sensitive**).

</div>

Example (board and notes): $A=[2,1,1,2,2,2,1,3]$, $\textsf{Distinct}(3,6)=\{1,2\}$, $k=2$. **“It was a research problem until twenty years ago or something”**; “a geometric problem with a lot of applications” (in the notes: listing the documents that contain a pattern, Muthukrishnan 2002).

<figure>
<img src="figs_prof/rmq_colors.png" />
<figcaption>Figure from the prof’s 2026 notes: the running example and <span class="sans-serif">distinct</span><span class="math inline">(3,6)</span></figcaption>
</figure>

Scanning $A[i..j]$ is the trivial solution, **$\Theta(j-i+1)$ even if $k$ is tiny**. The target written on the board: **$\tilde O(k)$**, i.e. $k$ times polylog factors ($k\log n$, $k\log^2 n$, …), and then exactly $\Theta(k)$.

## First attempts (12:40–17:50)

- **Mo’s algorithm** (“it is in your checklist, so good try”): **the queries must be offline**, “not always the case: some applications are online”. $\Theta((n+q)\sqrt n)$ time, i.e. with $q\ge n$ **$\Theta(\sqrt n)$ per query** (+$k$ to report): too much, “probably not in practice”.

- **Precompute all the answers**: $n^2$ ranges, each answer up to $n$ colors: **$n^3$ space**. Can we exploit that close ranges have similar answers? “I don’t know if it is possible.”

## Segment tree: “store the answer” (17:50–22:40)

**The golden rule of segment trees**: each node stores the answer for its range, here **the set of its colors, sorted**. A query takes the $O(\log n)$ canonical nodes and **merges $\log n$ sorted sequences**.

<figure>
<img src="board/l18_segtree_sets.jpg" />
<figcaption>Board, 22:20: the sets stored in the nodes (root <span class="math inline">{1, 2, 3}</span>, right child <span class="math inline">{1, 2, 3}</span>, then <span class="math inline">{2}</span>, <span class="math inline">{1, 3}</span>), <span class="math inline"><em>Θ</em>(<em>k</em>log<em>n</em>)</span> time, <span class="math inline"><em>Θ</em>(<em>n</em>log<em>n</em>)</span> space</figcaption>
</figure>

- **Time** **$\Theta(k\log n)$**: a color can appear in all the $O(\log n)$ canonical nodes (“quite reasonable that we can do in $\log n$ time per reported element, not more”).

- **Space** **$\Theta(n\log n)$**: a student said “linear”; no: **each element can appear in every node from its leaf to the root**, $\log n$ of them.

- **Bitmap or sorted list?** (a student’s question, 20:30) In general, not only here: **a bitmap pays off when the set is dense enough**; otherwise the explicit sorted sequence is better both in space and time (a bitmap must be scanned whole).

<figure>
<img src="figs_prof/rmq_segtree_sets.png" />
<figcaption>Figure from the prof’s 2026 notes: the same idea in the notes: <span class="sans-serif">distinct</span><span class="math inline">(3,6)</span> uses the nodes <span class="math inline">[3,3]</span>, <span class="math inline">[4,5]</span>, <span class="math inline">[6,6]</span> with sets <span class="math inline">{2}, {2}, {1}</span>: the color 2 is seen twice</figcaption>
</figure>

<sup>\[extra\]</sup> `l18::colored::SetSegTree` (sorted `Vec`s merged with deduplication) and its tests: with all colors distinct and $n=2^{10}$ it stores exactly $n(\log n+1)$ colors.

## The array $P$ of previous occurrences: pointers and a wall (22:40–30:00)

<div class="definition">

**$P[p]=$ the position of the previous occurrence of the color $A[p]$, or $-1$ if it is the first one.** For the example: **$P=[-1,-1,1,0,3,4,2,-1]$**.

</div>

“Pretend these numbers are pointers” — **indeed P is the name: pointers backwards**. Now take the range and think of its left end $l$ as **a wall**: **the interesting positions are only those whose pointer crashes into / traverses the wall**, i.e. **$P[p]<l$**. They are exactly **the first occurrences of each color inside the range**, so each color is found once.

<figure>
<img src="board/l18_pointers_P.jpg" />
<figcaption>Board, 30:40: the pointers backwards (position <span class="math inline"> − 1</span> means “none”), the wall at <span class="math inline"><em>l</em> = 3</span>, and <span class="math inline"><em>P</em></span>: in <span class="math inline">[3,6]</span> only <span class="math inline"><em>P</em>[3] = 0</span> and <span class="math inline"><em>P</em>[6] = 2</span> are <span class="math inline"> &lt; <em>l</em></span></figcaption>
</figure>

So $\textsf{Distinct}(i,j)$ becomes **report the positions $p\in[i,j]$ with $P[p]<i$**, without scanning: “if you do it in time proportional to the range, you can do the same on the original array, so we are not doing anything”. **It is no longer a query about the original array, it is a query about the pointers.** If the values in the range were sorted, the answer would be a prefix: **we want to find the smallest values first, and stop when we know there is nothing interesting below**.

## The Cartesian tree of $P$: green and red nodes (34:30–47:40)

Take the whole array ($l=0$) and **the (min) Cartesian tree of $P$**. Visit it from the root: **if the node is $<l$ (green) report it and go down to both children; if it is $\ge l$ (red) stop**.

<figure>
<img src="board/l18_green_red.jpg" />
<figcaption>Board, 37:20: the Cartesian tree of <span class="math inline"><em>P</em> = [−1,−1,1,0,3,4,2,−1]</span> with <span class="math inline"><em>l</em> = 0</span>: the three <span class="math inline"> − 1</span> are green (reported), the <span class="math inline">0</span> is red (stop); the subtree below it is never visited</figcaption>
</figure>

**Why $\Theta(k)$** (38:00–40:30). Here we were lucky (each green node had one child), but in general: **only leaves of the visited tree can be red** (we stop at a red node), the internal nodes are green and there are $k$ of them; **each green node has at most two red children**: **in total at most $3k$ nodes** ($k$ green + $\le 2k$ red). The notes say the same: $k$ internal nodes, at most $2k$ leaves.

**But one Cartesian tree for the whole array is not enough** (40:40–47:40). For a subrange you would start from the LCA of $i$ and $j$, but **the elements of the range can be spread** below it: “$i$ and $j$ are close to the end of a very big subarray, or at the beginning of another very big subarray”, represented by two huge subtrees, and **you touch many nodes that are not in your range**. **What we need is the Cartesian tree of each subarray** — of course too much space to store them all. **Can we build it on the fly?**

<figure>
<img src="board/l18_worst_case_tree.jpg" />
<figcaption>Board, 40:20: a generic visit: green internal nodes, red leaves (at most two per green node)</figcaption>
</figure>

## Building the Cartesian tree of $A[i..j]$ on the fly with RMQ (47:40–55:30)

**“What is the root of the Cartesian tree of the range? The minimum. Where? $\textsf{RMQ}(i,j)$.”** With a constant-time RMQ built once on the whole $P$:

> 1.  $m=\textsf{RMQ}_P(l,r)$, starting with $[l,r]=[i,j]$: **the root of the Cartesian tree of $P[l..r]$**;
>
> 2.  **if $P[m]\ge i$: stop** (red: nothing smaller below, every position in $[l,r]$ has $P\ge i$);
>
> 3.  otherwise **report $A[m]$** (green: a first occurrence) and **recurse on $[l,m-1]$ and $[m+1,r]$** — the two children.
>
> **$\Theta(k)$ time** (one $O(1)$ RMQ per visited node, $\le 3k$ nodes; $+1$ when $k=0$) and **$\Theta(n)$ space** (P and the RMQ of Solution \#4).

<figure>
<img src="board/l18_rmq_on_the_fly.jpg" />
<figcaption>Board, 56:00: the tree of the range built with RMQs. On the board the range is <span class="math inline">[2,6]</span>: root <span class="sans-serif">rmq</span><span class="math inline">(2,6)</span> (the <span class="math inline">0</span> at position 3), left child <span class="sans-serif">rmq</span><span class="math inline">(2,2)</span>; <strong>the right child is labelled <span class="sans-serif">rmq</span><span class="math inline">(3,6)</span> and then <span class="sans-serif">rmq</span><span class="math inline">(4,5)</span>: a slip, they are <span><span class="sans-serif">rmq</span><span class="math inline">(4,6)</span></span> (the <span class="math inline">2</span> at position 6) and <span><span class="sans-serif">rmq</span><span class="math inline">(4,5)</span></span></strong></figcaption>
</figure>

- **The surprising part** (51:20–53:50): “range minimum queries use the Cartesian tree of the whole array; and that is enough to obtain the Cartesian tree of any subarray.” Instead of looking for properties of the big tree, **use LCA queries and forget about the structure**: get the LCA, split, get the LCA, … **The LCA is guaranteed to be in the range**, so you skip all the nodes that are not interesting; in the big tree there are many nodes outside your range. “This is a side effect, since we were using RMQ as a black box.”

- A student: “something like the smaller ones are somehow hidden inside” — yes: you skip all the nodes which are not interesting for us.

<figure>
<img src="figs_prof/rmq_distinct_rec.png" />
<figcaption>Figure from the prof’s 2026 notes: the calls of <span class="sans-serif">distinct</span><span class="math inline">(3,6)</span> in the notes: 2 internal nodes (the two colors), 3 leaves (two empty ranges and one stop)</figcaption>
</figure>

## The prof’s code (from the notes)

    // prev[x] = previous position with the same color as a[x], or -1.
    pub fn previous_occurrences(a: &[i64]) -> Vec<i64> {
        let mut last = HashMap::new();
        a.iter()
            .enumerate()
            .map(|(x, &c)| last.insert(c, x as i64).unwrap_or(-1))
            .collect()
    }
    fn report(a: &[i64], prev: &[i64], st: &SparseTable, i: i64, l: i64, r: i64, out: &mut Vec<i64>) {
        if l > r {
            return;
        }
        let m = st.rmq(l as usize, r as usize);
        if prev[m] >= i {
            return; // no first occurrence in [l, r]
        }
        out.push(a[m]); // m is the first occurrence of its color in [i, j]
        report(a, prev, st, i, l, m as i64 - 1, out);
        report(a, prev, st, i, m as i64 + 1, r, out);
    }

- **`last.insert(c, x)` returns the old value**: that is exactly the previous occurrence (`None` $\to -1$). $P$ in $\Theta(n)$ expected time. (Colors are $\le n$: an array instead of the hash map gives worst-case $\Theta(n)$.<sup>\[extra\]</sup>)

- **The code uses the sparse table**, simpler but $\Theta(n\log n)$ space; **$\Theta(n)$ needs Solution \#4**.

- <sup>\[extra\]</sup> `l18::colored::distinct_counting` counts the calls: on random arrays it is **always exactly $2k+1$** (the recursion tree is a full binary tree: every internal node has two children, so leaves $=$ internal $+1$).

# Course plan and announcements (55:30–63:00)

- **Hands-On 3 = feedback on the notes.** Instead of a third hands-on, **each student takes care of one of the notes** and gives feedback directly to the prof: **“I don’t understand this part, I would prefer an example here, this is a right example to add, why not these exercises”**. **Send him an email with the topic you selected**; if a topic is too crowded he will say “choose another one”. Any topic of the notes (“we covered almost everything”). **It must show that you spent time on it**: “not just half an hour”, “the same time you would have spent on a hands-on”. He will send a message on Telegram. (You already did this: Applications of Binary Search.)

- **Plan**: next week two lectures (one is 02/12), the following week two more (the first on Monday 07/12, “between Sunday and a holiday: are you coming?”); **$18+4=22$ lectures, “which is enough”**. **Three, maybe four lectures of dynamic programming**, then **greedy algorithms in the last one**. He prefers to stop earlier because the last week is full of midterms.

- **DP notes will be published soon**: then everything is covered except greedy algorithms.

- **Exam**: “possible by the end of December, if you wish, or any time you want”: **send him an email or (better) a Telegram message** and he clusters the students in one or two days. “This is not an excuse to procrastinate: the sooner the better.”

- The jumps problem: a student asked him to describe two problems; he does one. **“I woke up at three in the morning, and while I was prompting Claude here and Claude there I found time to take a look at this”**; it is already in the notes. **“I’m not going to ask this question at the exam.”** (said jokingly, but said).

# Jumps between inversions (63:00–85:50, left open)

<div class="definition">

$A[0,n-1]$ of integers. **From $i$ you may jump to $j<i$ if $A[j]>A[i]$** (a larger value on the left) **or to $j>i$ if $A[j]<A[i]$** (a smaller value on the right). **For every $i$, find the largest value reachable from $i$** with any number of jumps.

</div>

- **Each inversion is a jump in both directions**: from the larger-on-the-left to the smaller-on-the-right and back. Not between $8$ and $10$: they are in order.

- Example (board): $A=[3,5,1,8,2,10,9,12,11]$. Inversions: $3$–$1$, $3$–$2$, $5$–$1$, $5$–$2$, $8$–$2$, $10$–$9$, $12$–$11$. **It is the largest value, not the largest distance**: from 3 you reach 1, from 1 the 5, from 5 the 2, **from 2 the 8**: **the answer for 3 is 8**.

<figure>
<img src="board/l18_jumps.jpg" />
<figcaption>Board, 85:40: the statement and the inversions of the example as arcs (a group <span class="math inline">3, 5, 1, 8, 2</span>, then <span class="math inline">10, 9</span> and <span class="math inline">12, 11</span>)</figcaption>
</figure>

## The discussion in class (71:00–85:50)

- **The largest value on my left is reachable in one jump** (if larger than me): a prefix maximum (“range maximum query from the beginning to my position”). From 2 you reach 8. **But is 8 the best for 2?** “We don’t know: from 8 there may be another path.”

- A student: **you can improve only through a smaller value on your right** (e.g. put a 1 after the 12: then 2 jumps to 1, and from 1 to 12). “Every number inherits the answer of a smaller value on its right.”

- **The idea reached at the end** (81:30): **for every number take the rightmost element smaller than it; with a range maximum query (“constant time”) the answer is the max up to there**. For 5: the rightmost smaller is 2, the max up to 2 is 8. “Now the point is how to find the rightmost”, and do we really need it for every element? **“Look at it from 5’s point of view and from 2’s point of view, and decide which one gives us a better…”**

- **He stopped there: “you have time until next Monday to fix it”.** L19 did not come back to it.

<sup>\[extra\]</sup> **The idea as stated is not complete**: applied once, it fails already on the board example. For the 1 at position 2 nothing is smaller on its right, the prefix gives 5, but **1 $\to$ 5 $\to$ 2 $\to$ 8**. And $[3,6,1,9,4]$: for 3 the rightmost smaller is the 1, the max up to it is 6, but $6\to4\to9$. The inheritance has to be followed (“answer of 2 = answer of 5”), i.e. you must reason on *groups*: next section. (`l18::jumps::lecture_idea_one_step`, tests `board_example` and `one_step_is_not_enough`.)

## The solution in the prof’s notes (not done in class)

1.  **Jumps are inversions, and every jump can be undone**: the graph with the inversions as edges is undirected; **the positions reachable from $i$ are the connected component (group) of $i$**, the answer is the max of the group.

2.  **Groups are intervals**, separated by the **cuts**: no inversion crosses the boundary between $i$ and $i+1$ iff **$\max(A[0..i])\le\min(A[i+1..n-1])$**. If the test fails, take $p\le i$ with the max on the left and $q\ge i+1$ with the min on the right: $A[p]>A[q]$ is an inversion; $i$ is $p$ or joined to it (smaller and on its right), $i+1$ is $q$ or joined to it: same group.

3.  **The min is over the whole suffix, not only the next value**: after position 2 the next value is 8, but the suffix min is the 2 after the 8 and $5>2$: no cut (that inversion lets the group “pass behind the 8”). Cuts in the example: after position 4 ($8\le9$) and after 6 ($10\le11$): groups $[0..4]$ max 8, $[5..6]$ max 10, $[7..8]$ max 12.

4.  **The same on the max Cartesian tree**: walk down the left spine ($12,10,8,5,3$); each node asks one question, “can it escape to the right?” (is some value after its range smaller?): yes $\Rightarrow$ it joins the group on its right; no $\Rightarrow$ it starts a new group. **“The tree finds the observation; the array gives the shortest code.”**

5.  **Linear scan** from the right with prefix maxima and the suffix min: **$\Theta(n)$**.

<figure>
<img src="figs_prof/rmq_inversions.png" />
<figcaption>Figure from the prof’s 2026 notes: the seven inversions and the three groups (thick border: the maximum of each group)</figcaption>
</figure>

<figure>
<img src="figs_prof/rmq_inversion_tree.png" />
<figcaption>Figure from the prof’s 2026 notes: the max Cartesian tree and its left spine</figcaption>
</figure>

    pub fn group_max(a: &[u64]) -> Vec<u64> {
        let n = a.len();
        let mut pmax = a.to_vec(); // pmax[i] = max of a[0..=i]
        for i in 1..n {
            pmax[i] = pmax[i].max(pmax[i - 1]);
        }
        let mut ans = vec![0; n];
        ans[n - 1] = pmax[n - 1];
        let mut smin = a[n - 1]; // min of a[i+1..]
        for i in (0..n - 1).rev() {
            ans[i] = if pmax[i] > smin { ans[i + 1] } else { pmax[i] };
            smin = smin.min(a[i]);
        }
        ans
    }

<figure>
<img src="figs_prof/rmq_scan.png" />
<figcaption>Figure from the prof’s 2026 notes: the scan from right to left on the example</figcaption>
</figure>

<sup>\[extra\]</sup> Why the answer at a cut is `pmax[i]`: the group ending at the cut contains the position of $\max(A[0..i])$ (every earlier group is $\le$ the values after its own cut). Tested against a BFS on the inversion graph (`group_max_vs_brute`). **Note: `group_max` panics on an empty array** (`a[n - 1]` with $n=0$); fine for the problem ($n\ge1$).

# The prof’s 2026 notes vs the lecture <sup>\[extra\]</sup>

- Same example and same path for colored range queries (segment tree of sets $\to$ $P$ $\to$ recursive RMQ). The notes **skip Mo and the $n^3$ precomputation**; they add the references (Muthukrishnan 2002, Sadakane: compressed space).

- The lecture explains the recursion as **visiting the Cartesian tree of $P[i..j]$**, the notes as a recursion tree of calls: it is the same tree.

- The jumps problem: in class only the statement and the first ideas; **the complete solution is only in the notes** (credited to Francesco Vesigna, the student who suggested it).

I checked the code and the numbers of these two sections ($P$, <span class="sans-serif">distinct</span>$(3,6)$ with 2 internal nodes and 3 leaves, the 7 inversions, the cuts after 4 and 6, the left spine, the answers): **no error found**.

# Exercises

> **Course page (checked 02/12/2026): no row for 25/11/2026** (nor for 23/11 and 30/11): nothing new. Mandatory exercises are the ones in **bold** on the page.
>
> **Spoken today**: fix the jumps problem “by next Monday” (E76); colored range queries with a segment tree (E75).
>
> **Still open, from earlier rows of this year’s table** (as the page shows them on 02/12/2026): **Powerful Array** (CF 86D), **mandatory** in the row of **16/11/2026** (Tree and Queries, same row, is *not* in bold); *Circular RMQ* (CF 52C), optional, row of 02/11/2026; **Nested Segments with segment trees**, mandatory, row of **26/10/2026**; **Nested Segments** (CF 652D), mandatory, row of **21/10/2026**; **Update the Array** (SPOJ UPDATEIT), mandatory, row of **19/10/2026**. **Hands-On 3**: row with date 10/01/2026 (the deadline).
>
> **Practice L18**: E74 previous occurrences $P$, E75 <span class="sans-serif">distinct</span> in $\Theta(k)$ with a recursive RMQ, E76 jumps between inversions in $\Theta(n)$, E77 count (not list) the distinct colors of many ranges offline with a Fenwick tree.

# Next time

**Dynamic programming** (L19, Monday 30/11), 3–4 lectures; then greedy algorithms.
