# **CPC — Lecture 2** Sliding Window Maxima: trivial solution $\cdot$ max-heap (and why it cannot delete) $\cdot$ **lazy delete** $\Theta(n\log n)$ $\cdot$ classic data structures $\cdot$ BST $\Theta(n\log k)$

> **Sources.** Recording `L_02.MP4` (file metadata: recorded **21/09/2026**; 98 min, complete) and its automatic transcript `L2_transcript.txt` (not revised); the prof’s board (`board/l2_*.jpg`) and, where it covers the same content, **his notebook** `SlidingWindowMaxima.pdf` (in `Lessons/L3`; pages 2–6 are this lecture); his note <https://pages.di.unipi.it/rossano/blog/2023/swm/> (Rust code); **your notes** `notes.md` and your `naive_sol.py` (checked: §<a href="#sec:yournotes" data-reference-type="ref" data-reference="sec:yournotes">9</a>). Everything marked <sup>\[extra\]</sup> is mine.
>
> Code: `Lessons/L2/src/claude.rs` (`cargo test -p l2`; your `lib.rs` only got the line `pub mod claude;`): `prof` = the code of the note **verbatim** (brute force, BST, heap); `lecture` = the board solutions in Rust (trivial, lazy heap, BST multiset, predecessor). Exercises: `Lessons/L2/practice`, E04–E06 (already there).
>
> **Highlights:** **general / to remember** **good: works, efficient, correct** **bad: pitfalls, wrong ideas, costs** **definitions and key results**

> **Where we are.** Second lecture. The course page titles this day “Solutions of Trapping Rain Water and Sliding Window Maxima”, but **Trapping Rain Water was not discussed**: at the end the prof asks to think about it, “we will discuss it next lecture” (it is in `L3.pdf`). The whole lecture is **Sliding Window Maxima (SWM)**, used to teach **the method**: example $\to$ trivial solution $\to$ the operations it needs $\to$ the best data structure for them. It ends at $\Theta(n\log k)$; **the linear solution (deque) is in L3**.

# The problem (0:30–4:50)

**“Please come to the lecture, not just watch the recording”: in class we discuss your doubts.**

<div class="definition">

Given an array $A[1,n]$ and an integer $k$, **find the largest element of each window of size $k$** (a window = a subarray of $k$ consecutive elements, sliding one position at a time: $n-k+1$ windows).

</div>

**Example** (board): **$A=1\,2\,3\,1\,4\,5\,2\,3\,1$, $k=3$ $\to$ $3,3,4,5,5,5,3$**. The prof also drew two “partial” windows starting before the array (the crossed ones): **some algorithms prefer to have them, others not — “just a minor detail”**; for now no.

*\[Prof notebook SlidingWindowMaxima.pdf (in Lessons/L3), page 2: see the PDF\]*

# Method, step 1–2: example and trivial solution (5:00–11:40)

> **The method** (repeated many times in the lecture, “for interviews and for your job”):
>
> 1.  **clarify the problem with a running example** — you may notice a *property* to exploit;
>
> 2.  **design a trivial solution** (correct, nothing clever);
>
> 3.  **understand which basic operations the trivial solution performs**;
>
> 4.  **find the best data structure supporting exactly those operations**.
>
> **This gives in “ten minutes” a solution that is often good enough**; the optimal one needs properties of the problem and more effort.

**Trivial solution**: slide the window, for every window scan its $k$ elements and compute the max.

```
r = []
for i in range(1, n-k):         # board, 1-based ("like in the course: take care when translating")
    M = A[i]
    for j in range(i, i+k):
        M = max(M, A[j])
    r.append(M)
```

**As written the bounds are only indicative** <sup>\[extra\]</sup>: with Python’s `range` and 1-based $A$ the outer loop should be `range(1, n-k+2)`; your `naive_sol.py` (0-based, `range(0, len(A)-k+1)`) is correct. “Is this the shortest program? Of course not: `max` on the window replaces the inner loop — but this shows explicitly that there is an inner loop.”

**Running time** **$\Theta(nk)$**: $n-k+1=O(n)$ windows, $\Theta(k)$ each. **$O$ vs $\Theta$** (7:50): **$\Theta$ = an upper bound that is also reached by at least one instance of every size $n$**: more informative than $O$ (“the best you can say about that algorithm”).

# Step 3: the operations — a multiset (11:40–17:30)

From one window to the next, **the first element of the previous window is removed and a new element is inserted**. So the window is a **multiset of $k$ elements** on which we need:

<div class="center">

****remove** an element **insert** an element **report the maximum****

</div>

**The trivial solution is just the most trivial data structure for these operations**: the $k$ elements in an unsorted array; remove = scan, insert = append, max = scan: **$\Theta(k)$ per window**.

*\[Prof notebook SlidingWindowMaxima.pdf (in Lessons/L3), page 3: see the PDF\]*

****Big question:** what is the best data structure supporting these operations?** — **you need to know the classic data structures** (“refresh the ones of your first year”) **and map each to the standard library of your language**, with the complexity of its operations.

# Step 4, first try: the max-heap (17:30–35:40)

Students immediately said *max-heap* (“every student gives me this answer since the beginning: because of the word *max*”). The heap is **one implementation of the **priority queue**** (“not the only one: Fibonacci heaps and many others”).

<div class="definition">

Store a set $S$ of values and support: **<span class="sans-serif">Max</span>$(S)$ $O(1)$**, **<span class="sans-serif">Insert</span>$(x,S)$ $\Theta(\log|S|)$**, **<span class="sans-serif">ExtractMax</span>$(S)$ $\Theta(\log|S|)$**.

</div>

- Binary heap: **a complete binary tree stored in an array**; **max-heap property: every node $\ge$ its children** $\Rightarrow$ the max is the root.

- <span class="sans-serif">ExtractMax</span>: swap the root with the last element, remove it, call <span class="sans-serif">max-heapify</span> on the root (push the small key down, swapping with the larger child): $O(\log n)$. <span class="sans-serif">Insert</span>: append as a leaf and push it up. **“Not so important to remember how: always remember which operations are supported.”**

- **No delete of an arbitrary element**: to delete you need its *position*; **a heap has no search** (you cannot go left/right as in a BST), and keeping the positions needs another structure (a hash map…): expensive. **So standard libraries do not offer it.**

*\[Prof notebook SlidingWindowMaxima.pdf (in Lessons/L3), page 4: see the PDF\]*

## Your own heap with pointers: $\Theta(n\log k)$, but never do it (36:00–44:20)

Since the problem is a *sliding window*, we could implement our own heap and **store in each cell of the window a pointer to its node in the heap**: then deleting the element that leaves the window is possible (follow the pointer, remove that node), $\Theta(\log k)$; **overall $\Theta(n\log k)$**.

![image](board/l2_heap_pointers.jpg)

*Board, 40:40: “we cannot delete arbitrary elements”, the window ($k=6$) with pointers into the heap*

**“Something you will never implement”: unreadable code, “spaghetti pointers”, probably slow (jumps in memory, a heap not as optimized as the library’s), hard to modify, unsure if correct.** Only “if you are forced to”, e.g. in an interview.

# The standard heap with lazy delete: $\Theta(n\log n)$ (44:20–64:00)

With the standard heap we can insert, ask for the max and extract the max — no delete. **Idea: be lazy.**

- Don’t remove the element that leaves the window. **When the max is outside the window, extract it and look at the next max**.

- **Is it safe to throw it away forever?** **Yes: the window moves right, an element on its left will never be in a window again.**

- **How do we know if it is in the window?** Store **pairs $\langle$value, position$\rangle$**: value = key of the heap, position = satellite data.

*\[Prof notebook SlidingWindowMaxima.pdf (in Lessons/L3), page 5: see the PDF\]*

**Running time** (48:10). Each operation costs $\log$ of the size of the heap — **which is not $k$: being lazy, the heap can contain up to $n$ elements** $\Rightarrow$ $\log n$.

- **Wrong analysis**: $n$ windows $\times$ the maximum cost of a window; a single window can extract up to $n$ elements $\Rightarrow$ $n^2$. **Too pessimistic: windows do not all cost the same.**

- **Right analysis: count the operations overall.** **$\#\text{insertions}=n$; every element is inserted once and extracted at most once, so $\#\text{extractions}\le\#\text{insertions}=n$.**

<div class="center">

**$\Theta\big((\#\text{insertions}+\#\text{extractions})\log n\big)=\Theta(n\log n)$**

</div>

> **“Every time we are lazy, one iteration may be much more costly than the others: measure the cost overall.”** **The argument is always the same: bound the cost of something with respect to something else — you cannot extract more than you inserted.** “It will happen many times in this course.”

<sup>\[extra\]</sup> `l2::claude::lecture::lazy_heap` counts the extractions and the tests check $\le n$; test `heap_size_can_grow_to_n`: on an increasing array nothing is ever extracted and the heap reaches $n$ elements. The prof’s note has the same algorithm in Rust (`prof::heap`, verbatim):

    pub fn heap(nums: &Vec<i32>, k: usize) -> Vec<i32> {
        let n = nums.len();
        if k > n { return Vec::<i32>::new(); }
        let mut heap: BinaryHeap<(i32, usize)> = BinaryHeap::new();
        for i in 0..k - 1 { heap.push((nums[i], i)); }
        let mut maxs = Vec::with_capacity(n - k + 1);
        for i in k - 1..n {
            heap.push((nums[i], i));
            while let Some((_, idx)) = heap.peek() {
                if *idx < i - (k - 1) { heap.pop(); } else { break; }
            }
            maxs.push(heap.peek().unwrap().0);
        }
        maxs
    }

(Here compressed in fewer lines; the file has it with the original layout.) **The note says it is often faster in practice than the BST solution**, although theoretically slightly worse.

## Digression: and the AI tools? (65:40–67:20)

The prof asked how many use AI tools for coding (“everybody is doing it now, industry too”). **In his experience they are not very good at algorithms: “I have to provide a lot of hints to get what I want; usually they go with the trivial solution.”** “We will investigate this when we have all the solutions.”

# Classic problems and their data structures (67:30–72:30)

**“If there is something you should remember about this course”: the classic data structures, which problem each solves, its operations and their cost, and the implementation in your language.** They are classic because they recur in every task.

<div class="center">

| problem        | operations                                  | data structure                                 |
|:---------------|:--------------------------------------------|:-----------------------------------------------|
| priority queue | insert, max, extract-max                    | **heap**                                       |
| dictionary     | insert, delete, search (+ satellite data)   | **hash map** (Python dict/set, unordered maps) |
| predecessor    | the above + min/max, successor, predecessor | **(balanced) BST**                             |

</div>

“BBST”: the first B is *balanced*; AVL, 2-3 trees, red-black trees… **“How many of them do I remember? None.”** No need for the technical details: know the operations and use the standard implementation.

## Digression: why Rust uses B-trees (72:50–80:10)

In a B-tree each node has up to $B$ children (and $B-1$ keys): **$\log_B n$ levels** instead of $\log_2 n$. **But fewer levels does not mean fewer comparisons**: choosing the child costs $\log B$ (binary search) or $B$ (scan), so $\log_B n\cdot\log B=\log_2 n$ comparisons.

![image](board/l2_btree.jpg)

*Board, 80:00: $\log_2 n$ vs $\log_B n\cdot\log B$*

**The point is memory**: **“the bottleneck is not the CPU, it is the access to memory”**. A binary tree loads $\log n$ cache lines, each access unpredictable (you cannot prefetch, you don’t know left or right), using one key per line; a B-tree loads **fewer cache lines, using all the data in each**. **“Especially if you want very fast algorithms, keep cache lines and memory in mind.”**

# The predecessor problem and the BST solution (80:20–94:10)

<div class="definition">

Store a set $S$ supporting **<span class="sans-serif">Insert</span>$(x)$, <span class="sans-serif">Delete</span>$(x)$, <span class="sans-serif">Search</span>$(x)$** (these three alone = the *dictionary problem* $\to$ hash map), **<span class="sans-serif">Max</span>/<span class="sans-serif">Min</span>, <span class="sans-serif">Successor</span>$(x)$, <span class="sans-serif">Predecessor</span>$(x)=\max\{y\in S \mid y\le x\}$**. **A balanced BST does all of them in $\Theta(\log|S|)$.**

</div>

![image](board/l2_pred_ops.jpg)

*Board, 93:00: the operations; example $S=\{1,3,4,\ldots,8\}$, $x=5$: predecessor 4*

- Example: **$x=5$ $\to$ predecessor 4**; $x$ itself need not be in $S$. (The board shows $1,3,4$ and $8$; the transcript says “1, 3, 4, 7, 8” — either way the answer is 4.)

- Min: always go left; max: always go right. **The min is not necessarily a leaf**: it can be an internal node (with a right child).

- **Balanced** does not mean complete: **for every node the heights of the two subtrees differ by at most some bound**, which guarantees logarithmic height. A complete tree is balanced, not vice versa.

- Insert: go down to an empty spot, attach, rebalance. Delete: three cases on the number of children. Successor/predecessor “a bit harder”. All $O(\log n)$.

**Why not always a BST**, if it supports everything? (88:00) **Fewer operations (or more restrictions) allow faster solutions**: only insert/delete/search $\to$ **hash map, faster**; only insert/max/extract-max $\to$ **heap, faster and smaller** (an array, no tree structure to store); **small integer keys** $\to$ maybe direct access is even better. **Identify the data structure that provides exactly the operations you need, “and potentially no more”: the more operations, the slower.**

*\[Prof notebook SlidingWindowMaxima.pdf (in Lessons/L3), page 6: see the PDF\]*

**SWM with a BST** (92:10): **store the window in a BST: insert the new element, delete the one that leaves, ask for the max**: **$\Theta(n\log k)$** — “nothing easier”; **the best we have so far**. <sup>\[extra\]</sup> A BST stores a *set*: repeated values need care. The prof’s note stores pairs `(value, position)` in a `BTreeSet` (and keeps the max so far to call `last()` less often):

    for (i, &v) in nums.iter().enumerate() {
        set.insert((v, i));
        max_sf = max_sf.max(v); // keep track of the max so far to avoid a costly query to the set
        if i >= k {
            set.remove(&(nums[i - k], i - k));
            if max_sf == nums[i - k] { max_sf = set.last().unwrap().0; }
        }
        if i >= k - 1 { maxs.push(max_sf); }
    }

(Excerpt of `prof::bst`.) `lecture::bst_multiset` uses instead a `BTreeMap` value $\to$ multiplicity (practice E06).

# Wrap-up and what comes next (94:10–98:10)

- **“We spent two hours, but once you isolate the operations and have a clear picture of the classic data structures, you reach this point in ten minutes — and with a prompt to Claude you have a solution to your task.”**

- $\Theta(n\log k)$ is a factor $\log k$ from the optimum, **which is linear** (next lecture: “quite elegant, but it needs more intellectual effort”). **The optimal solution is needed only if this is in the hot loop of your application**; otherwise “this solution you find in ten minutes is more than enough, move on”. **A quadratic one “will kill your application”.**

- **Homework: look at the other problem in the lecture slides, *Trapping Rain Water*, think about it and try to find a solution: we discuss it next lecture.**

- “I really want your opinion about the lectures: let me know.”

# Your notes, checked against the recording

> Your `notes.md` follow the lecture closely (multiset, heap, own heap with pointers $\Theta(n\log k)$, lazy delete and its amortized count, method in 5 points, B-trees, predecessor). To fix:
>
> 1.  In the naive pseudocode: **`for i = 0 to n-1`** should stop at **$n-k$**, and **`for j=1 to k-2`** should go to **$k-1$**. Your `naive_sol.py` is correct (I ran it on your example and on 3000 random arrays against `max(A[i:i+k])`).
>
> 2.  “At most $n-k$ extraction of the max for each window $\Rightarrow n(n-k)\approx n^2$”: that is the *wrong* (pessimistic) analysis the prof discussed; your next line has the right one ($\le n$ extractions overall). The heap size is up to $n$, so each operation is $\log n$, not $\log k$.
>
> 3.  Your `src/lib.rs` contains only a comment: I left it as it was and added `pub mod claude;`.

# Exercises

> **Course page, row of 21/09/2026** (“Solutions of Trapping Rain Water and Sliding Window Maxima”, notes: blog `2023/swm`): **Trapping Rain Water** (LeetCode 42) and **Sliding Window Maximum** (LeetCode 239), both **mandatory**.
>
> **Said in class**: think about Trapping Rain Water (“in the slides”) before the next lecture.
>
> **Still open from earlier rows (2026)**: **Kadane’s algorithm** (LeetCode 53), mandatory in the row of **16/09/2026**; Leaders in an array, Missing number (optional, same row).
>
> **Practice L2**: E04 SWM trivial, E05 heap with lazy delete, E06 BST (multiset).

# Next time

L3 (23/09): the **linear-time solution with a deque** (right leaders), and Trapping Rain Water — see `Lessons/L3/L3.pdf`.
