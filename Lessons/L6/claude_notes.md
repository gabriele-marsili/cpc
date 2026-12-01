# CPC — Lecture 6 (05/10/2026): majority with insertions and deletions, Misra–Gries, chessboard puzzle, binary search for the answer (start)

*Markdown version of L6.pdf (same content; highlights only in the PDF).*

**Sources.** Recording `L_06.MP4` (file metadata: recorded
**05/10/2026**; 99:35, complete; downloaded from Teams on 28/11) and its
automatic transcript `L6_transcript.txt` (not revised); the prof’s board
(frames of the recording, `board/l6_*.jpg`); your notes `notes.md`,
taken in class (they match the recording). Pictures of last year’s notes
(`Lessons/L5/Pearls_2025.pdf`, `Binary_search_2025.pdf`) are marked
<sup>\[last year’s notes\]</sup>. The prof’s 2026 notes on the first
half of this lecture:
<https://pages.di.unipi.it/rossano/blog/2026/pearls/> (sections
“Supporting insertions and deletions” and “Misra–Gries”).
<sup>\[extra\]</sup> marks my additions (not said in the lecture).  

> **This replaces the provisional version of 05/10**, written from your
> notes and last year’s notes before the recording was available. What
> changed:
>
> - The chessboard puzzle was only *stated*: “we will discover next
>   lecture”. Its solution (and the follow-up with two squares of
>   different colours) is in `Lessons/L7/L7.pdf` and `L8.pdf`.
>
> - The car and the fuel was only *stated* (“think about it”), as
>   motivation for the technique: the solution with binary search is in
>   `L7.pdf`.
>
> - Social distancing was stated and solved *in outline* (binary search
>   over $d$ + greedy check); the refinement “$d^*\le\ell/c$” is left as
>   a question (answered in L7).
>
> - Not in this lecture: Alice & Bob (L8), the binary search code,
>   integer square root and exponential search (not in L6–L8 nor in any
>   later recording so far; they stay in the appendix, from the blog).

Code: `Lessons/L6/src/lib.rs` (`cargo test -p l6`). Exercises:
`Lessons/L6/practice`, E22–E27 and the new E73
(`cargo test -p practice_l6`).

# Recap: Boyer–Moore (0:00–7:30)

This lecture is still about the series of algorithms that use (almost)
constant extra space and solve problems that look impossible in that
space.

<div class="definition">

The majority element of $A[1,n]$ is an element occurring at least
$\frac n2+1$ times. Report it if it exists, otherwise any element.

</div>

- Trivial: a hash map (dictionary) of the occurrences: linear time, but
  space proportional to the number of distinct elements (linear in the
  worst case).

- Boyer–Moore: candidate $c$ and counter $z$ (“the votes received by the
  candidate”). Initially $c=A[0]$, $z=1$. Scan left to right: if
  $A[i]=c$, $z\mathrel{+}=1$, otherwise $z\mathrel{-}=1$; if $z=0$,
  $c=A[i]$ and $z=1$. Linear time, constant extra space, three or four
  lines of Python.

<div class="center">

![image](board/l6_boyer_moore.jpg)  
Board, 7:40: the run on $A=[5,3,1,1,2,3,1,1,1]$; the arcs pair each
occurrence of 1 with an element it “kills” (recording L_06.MP4)

</div>

**Why it works** (the arcs): the majority element has enough occurrences
to kill every other element (each occurrence is paired with a different
element), so at the end if a majority element exists, $c$ is it. $z$ is
not its number of occurrences (other elements kill some of them). If the
majority is not guaranteed, a second pass counts $c$ and checks.

# Insertions? Deletions? (7:35–11:55)

- **Insertions: yes.** The answer does not depend on the order of the
  elements (it is permutation independent): inserting anywhere is like
  appending at the end, and Boyer–Moore just processes the new element.

- **Deletions** (remove one occurrence of an element currently present):
  no. Boyer–Moore keeps only one candidate and one counter: if deletions
  kill the candidate and its counter reaches 0, some other element
  should become the candidate, but we know nothing about the other
  elements.

It seems we must keep the occurrences of all the elements. Surprisingly,
no: there is an algorithm supporting both insertions and deletions
without storing them, using logarithmic (instead of constant) space.

# Majority with bit counters (12:40–27:40)

Idea: use the binary representation of the numbers. For every bit
position keep two counters: how many elements have a 0 and how many a 1
there. If a majority element exists, it has enough occurrences to “win
the election” in every position: its $i$-th bit is the majority bit of
position $i$.

<div class="center">

![image](board/l6_bitcounters.jpg)  
Board, 23:20: $A=[5,3,1,1,2,3,1,1,1]$ in binary (columns), counters per
bit and the majority bits $001=1$ (recording L_06.MP4)

</div>

Example (most significant bit first): 8 zeros and 1 one $\to 0$; 6 zeros
and 3 ones $\to 0$; 1 zero and 8 ones $\to 1$: the candidate is $001=1$.
(The transcript says at 16:55 “its most significant bit is one”: a slip,
the board says 0.)

#### Is it better than Boyer–Moore? No (asymptotically).

Every element is scanned bit by bit:

> time $\Theta(n\log u)$, space $\Theta(\log u)$, where $u$ is the
> maximum in $A$ (“if the max is huge you need a lot of bits”).

#### Open question from the prof (20:40–22:50).

Which one is faster in practice? This one may be very competitive with
SIMD instructions (many bits at once, one register for the zeros and one
for the ones) and it has no `if`, while Boyer–Moore’s `if` may cause
branch mispredictions. “More a project to do in Rust: if you do it, send
me an email” (exercise E73 is a starting point).

#### Deletions: just decrease the counters.

<div class="center">

![image](board/l6_deletions.jpg)  
Board, 27:40: delete five 1’s ($D$ above the array): the counters become
$3|1$, $1|3$, $1|3$, so the candidate is $011=3$ (recording L_06.MP4)

</div>

After deleting the five 1’s the set is $\{5,3,2,3\}$ and the counters
give $011=3$. 3 occurs exactly half of the time: it is not a majority (a
tie), but the algorithm already reports it, and if we insert another 3
it becomes the majority. Insertions likewise just increase the counters.

#### Q&A (26:00–27:40).

There is no final check: we only report the majority element if it
exists, an arbitrary value otherwise. To also check, you need the real
occurrences (an adversary can move the majority at every step by
deleting one element and inserting another): not possible in logarithmic
space.

# Misra–Gries heavy hitters (28:00–50:30)

## The problem: what do we have to find?

<div class="definition">

Given an array $A$ of $n$ elements and a number $T$, find **all**
the elements occurring **more than $n/T$ times**, i.e. at least
$\lfloor n/T\rfloor+1$ times: the heavy hitters.

</div>

(The board writes “at least $\frac nT+1$ times”: with integer division
it is the same thing.)

**Example<sup>\[extra\]</sup>.** $A=[5,3,1,1,2,3,1,1,1]$, $n=9$,
$T=3$: we need at least $\lfloor 9/3\rfloor+1=4$ occurrences. The
element 1 occurs 6 times (yes), 3 twice, 5 and 2 once (no). **Answer:
$\{1\}$.**

- There are at most $T-1$ heavy hitters: $T$ elements with more than
  $n/T$ occurrences each would need more than $n$ positions. There
  may be fewer, or none.

- $T=2$ is the majority problem (more than half of the array).

- The constraint: one left-to-right scan and memory proportional to
  $T$, not to the number of distinct elements (otherwise a hash map of
  all the counts is enough).

#### Why it matters: streaming.

E.g. inside a router, looking at packets: the elements are the IP
addresses of the senders (or destinations) and we want the ones
congesting the network, without memory for all of them. At any time we
can say “these are the candidates”: if a heavy hitter exists it is among
them.

#### History.

The solution was published by Misra and Gries (“maybe in the eighties”,
in fact 1982<sup>\[extra\]</sup>), forgotten, and rediscovered by two
papers independently when the problem became hot in network and database
analysis (the prof says “around 2005–2006”; <sup>\[extra\]</sup> the
papers by Karp–Shenker–Papadimitriou and Demaine–López-Ortiz–Munro are
of 2002–2003). Surprisingly, it is an easy generalization of
Boyer–Moore.

## The data structure: what do we use?

One dictionary $K$: element $\to$ counter (in Rust,
`HashMap<i64, usize>`). Nothing else.

- The keys of $K$ are the **candidates**; after each element has been
  processed there are at most $T$ of them.

- The counter of a candidate is a number of “lives”. It is not its
  number of occurrences.

## The algorithm

Read the elements one at a time. For each element $e$:

1.  if $e$ is already in $K$, add 1 to its counter;

2.  otherwise insert $e$ with counter 1;

3.  if now $K$ has **more than $T$ keys**, subtract 1 from **every**
    counter (the new one too) and remove the keys that reach 0.

``` python
K = {}                      # element -> counter
for e in A:
    if e in K:
        K[e] = K[e] + 1
    else:
        K[e] = 1
        if len(K) > T:
            for k in list(K):
                K[k] = K[k] - 1
                if K[k] == 0:
                    del K[k]
```

(Pseudocode from the board. <sup>\[extra\]</sup> Two changes to make it
run in Python: the first line, and `list(K)` instead of `K.keys()`,
because you cannot delete keys while iterating over them.)

#### Python digression (35:20).

Never write `for i in range(len(A))` to scan an array: `for e in A`. (He
sees it a lot in his course for data science students.)

#### Step by step<sup>\[extra\]</sup>.

$A=[5,3,1,1,2,3,1,1,1]$, $T=3$. In $K$, `1:2` means “element 1,
counter 2”.

<div class="center">

| step | read $e$ | what happens                   | $K$ afterwards          |
|:----:|:-----------|:-------------------------------|:--------------------------|
|  1   | 5          | new                            | `{5:1}`                   |
|  2   | 3          | new                            | `{5:1, 3:1}`              |
|  3   | 1          | new                            | `{5:1, 3:1, 1:1}`         |
|  4   | 1          | already in $K$: $+1$       | `{5:1, 3:1, 1:2}`         |
|  5   | 2          | new, 4 keys $>3$: all $-1$ | `{1:1}` (5, 3, 2 removed) |
|  6   | 3          | new                            | `{1:1, 3:1}`              |
|  7   | 1          | $+1$                         | `{1:2, 3:1}`              |
|  8   | 1          | $+1$                         | `{1:3, 3:1}`              |
|  9   | 1          | $+1$                         | `{1:4, 3:1}`              |

</div>

The candidates at the end are **1 and 3**. 1 is a heavy hitter; 3 is not
(it occurs only twice): a false positive.

## Second pass: from candidates to the answer<sup>\[extra\]</sup>

The guarantee is only one way: every heavy hitter is in $K$, but not
everything in $K$ is a heavy hitter. So scan $A$ again, count the
real occurrences of the candidates only, and keep those with at least
$\lfloor n/T\rfloor+1$: here 1 occurs 6 times (keep), 3 occurs 2 times
(drop). In a real stream you cannot read the data twice, and you keep
the candidates.

## Why a heavy hitter cannot disappear

In class: as in Boyer–Moore, every occurrence of an element we must
report kills some other element, and there are enough of them to
survive. <sup>\[extra\]</sup> In numbers:

1.  A “subtract 1 from all” round happens when $K$ has $T+1$
    different keys: it throws away **$T+1$ occurrences**, one for each
    of those elements.

2.  The array has only $n$ occurrences, so there are **at most
    $n/(T+1)$ rounds**.

3.  One round removes at most 1 from the counter of a given element
    $x$.

4.  A heavy hitter has more than $n/T$ occurrences, which is more than
    $n/(T+1)$: it gains more than the rounds can take away, so its
    counter is positive at the end.

In the example: at most $9/4$, so at most 2 rounds (there was 1);
element 1 has 6 occurrences.

#### Size of $K$.

In class: adding a new element decreases the others, so some of them get
killed. <sup>\[extra\]</sup> When a $(T+1)$-th key appears, the new
key has counter 1, so the round removes at least that one: $K$ goes
back to at most $T$ keys.

## Running time: amortization (41:00–50:30)

<div class="center">

![image](board/l6_misra_gries.jpg)  
Board, 50:40: the cost of an iteration of the inner loop on $k$ is
charged to an earlier occurrence of $k$ (recording L_06.MP4)

</div>

The naive bound is $O(n\cdot T)$: $n$ elements times the inner loop
over $K$ ($|K|\le T$). Students tried to find a bad case; the right
point of view is not to look at the current element $e$, but at the
element $k$ whose counter is decreased: if we decrease $K[k]$, an
earlier occurrence of $k$ increased it. Charge the cost of the
decrement to that occurrence. We cannot decrease a counter more often
than the element occurred, so the total cost of all inner loops is at
most $n$:

> Misra–Gries: $\Theta(n)$ time, $O(T)$ space.

General lesson: when a loop inside another loop looks suspicious, either
the algorithm is slow (cost = product of the iterations) or the cost of
the inner loop must be amortized over something that happened before,
often the insertion of the element you are now deleting. We will see
this argument over and over again. <sup>\[extra\]</sup> Code of the
whole algorithm, second pass included: `misra_gries` and `heavy_hitters`
in `Lessons/L6/src/lib.rs` (**spoiler** for exercise E23).

#### Written notes.

Instead of writing all this again, the prof gave last year’s notes on
Teams (50:35): pages 14–17 of `Pearls_2025.pdf` (in `Lessons/L5`).

<div class="center">

![image](board/pearls2025_p16.png)  
<sup>\[last year’s notes\]</sup> `Pearls_2025.pdf` p. 16: Misra–Gries

</div>

<div class="center">

![image](board/pearls2025_p17.png)  
<sup>\[last year’s notes\]</sup> `Pearls_2025.pdf` p. 17: running time

</div>

# Puzzle: dominoes on a mutilated chessboard (51:30–60:20)

Puzzles are completely optional: not asked at the exam, solutions
discussed in the next lectures. Why puzzles: he loves them, and code
interviews used to ask them (they stopped because candidates know them
by heart). Digression on Martin Gardner (mathematical games column in
Scientific American, in Italy “Le Scienze”; *The Annotated Alice*).

<div class="center">

![image](board/l6_chessboard.jpg)  
Board, 60:00 (recording L_06.MP4)

</div>

An $8\times8$ chessboard without the **top-left and bottom-right**
squares: **can it be covered with dominoes** ($2\times1$, horizontal or
vertical, one piece per square)? Not solved in this lecture (“we will
discover next lecture”): see `L7.pdf` (parity argument) and `L8.pdf`
(two squares of different colours).

# Techniques and a checklist (60:30–64:00)

In this lecture and the next ones: three super easy but powerful
techniques (binary search for the answer, then two pointers and sweep
line in L7).

> Keep a checklist of techniques (written or mental) and go over it
> before attacking a problem: pick the most promising ones and try them.
> Interview problems rarely need original ideas; a harder problem is one
> that needs several techniques stacked one after the other. Once you
> know a technique, a new problem that needs only it looks like “just
> another example”. Tip for interviews: pretend you don’t know, reason,
> then “discover” the technique.

# The car and the fuel (64:00–72:30): only the statement

<div class="center">

![image](board/l6_car.jpg)  
Board, 72:00 (recording L_06.MP4)

</div>

A car starts at the beginning of a straight track with points
$p_1,\dots,p_n$; the last one is the **goal**. Input: the distances
$d_1$ (start to $p_1$), $d_2$ ($p_1$ to $p_2$), …; $F$ = fuel consumed
per km; $f_i$ = litres you can refill at $p_i$; the tank has infinite
capacity. Compute $G^*$ = the minimum amount of fuel in the tank at the
beginning needed to reach the goal (you can only refill when you reach a
point). The prof stops here on purpose: “don’t ruin everything by
presenting the optimal solution”. With the technique below the problem
becomes “an old problem”: the solution is in `L7.pdf` (and
<sup>\[extra\]</sup> `l6::min_initial_fuel`, `min_initial_fuel_linear`).

# Binary search for the answer (72:36–77:35)

Binary search: compare with the **middle** element because, whatever the
answer, it excludes half of the candidates (the next element would
exclude none in the worst case). What are we asking? A predicate,
e.g. “is the current element less than the key?”. On a sorted array its
answers are

<div class="center">

![image](board/l6_bs_answer.jpg)  
Board, 78:00 (recording L_06.MP4)

</div>

$$T\,T\,T\,\dots\,T\,F\,F\,\dots\,F$$ and we look for the point where
the answer changes (the last $T$ or the first $F$, depending on the
predicate; it may also be $F\dots F\,T\dots T$).

> Binary search for the answer: it applies to any problem, not only
> searching, where a predicate is true up to some point and false from
> there on: binary search finds the changing point with a logarithmic
> number of evaluations of the predicate.

# Social distancing (78:00–99:20)

<div class="center">

![image](board/l6_social.jpg)  
Board, 94:20: $n=5$ intervals on $[0,\ell]$, $c=8$ people; $d^*$ = max
min distance (recording L_06.MP4)

</div>

**Problem** (designed during the pandemic): $n$ non-overlapping
intervals of different lengths on a line, the last one ending at $\ell$;
place $c$ people on the intervals (anywhere you like) so that the
minimum distance between two people is maximized: $d^*$ = max min
distance. In the example $c=8$, $n=5$, and the placement on the board is
not optimal (moving one person to another interval increases the minimum
distance).

#### Students’ ideas (82:00–89:00).

Put people at the leftmost and rightmost points, then recursively in the
middle; divide $[0,\ell]$ into $c$ blocks of size $\ell/c$ and put one
person at the beginning of each block. Prof: the regions may not be
equally dense (all intervals at the two ends, nothing in the middle) and
then these are far from the optimum; these are heuristics, “the
beginning of a long journey” with original ideas, not binary search.

#### Binary search for the answer (89:00–94:00).

Guess a distance $d$ and ask: can the people be placed with minimum
distance at least $d$? If $d^*=100$, for $d=10$ yes, for $d=1000$ no:
yes for every $d\le d^*$, no for every $d>d^*$, and $d^*$ is the last
yes. Start with $d=\ell/2$: if no, discard $(\ell/2,\ell]$; if yes, go
right. $\log\ell$ evaluations of the predicate.

#### Evaluating a target $d$ (94:00–98:00): greedy.

<div class="center">

![image](board/l6_social_check.jpg)  
Board, 99:20: target $d$; the first person on the leftmost point, the
next one at distance $d$ or at the beginning of the next interval
(recording L_06.MP4)

</div>

Place the first person at the **leftmost possible point**; place the
next one at distance $d$ if that point is inside an interval, otherwise
**at the beginning of the next interval**; and so on. If a placement
exists, this one is valid (it maximizes the possibilities): if $c$
people fit, $d$ is feasible, otherwise not. Linear time, $\Theta(n+c)$.

> Social distancing: $\log\ell$ evaluations, each $\Theta(n+c)$:
> $\Theta((n+c)\log\ell)$ (“$n\log\ell$”; at 98:43 he says “$n\log n$”,
> a slip).

#### Left as a question (98:50).

“$\log\ell$ can be improved a bit: there is no need to try $\ell/2$ if
$c=8$. Think about it, we will keep discussing next lecture.” (On the
board: a segment of length $\ell/c$ and “$\times2$”.) The answer,
$d^*\le\ell/c$ hence $\Theta((n+c)\log(\ell/c))$, is in `L7.pdf`.

<div class="center">

![image](board/bs2025_p3.png)  
<sup>\[last year’s notes\]</sup> `Binary_search_2025.pdf` p. 3: social
distancing

</div>

#### End.

“See you on Wednesday”, in room X2 (a trial: “we decide if we like it or
not”).

# Exercises

**Course page, row of 05/10/2026** (“Binary search for the answer”;
references: Rossano’s notes, USACO Guide, two pointers technique): *Find
First and Last Position of Element in Sorted Array*, *Find the minimum
in a rotated sorted array*, *Search for a peak in an (unsorted) array*.
The page row is the prof’s plan; in class this year only the technique
and social distancing were done (two pointers came in L7).  
**Said in class**: think about the chessboard and the car (solutions
next lecture); improve the $\log\ell$ of social distancing; (optional
project) Boyer–Moore vs bit counters with SIMD, in Rust.  
**Practice** (`Lessons/L6/practice`): E22 bit counters, E23 Misra–Gries,
E26 social distancing (done in class); E24, E25, E27 (binary search
code, square root, exponential search) are *not* from this lecture;
**new E73**: majority with bit counters on a static array vs Boyer–Moore
(the prof’s question).

# Not done in class: binary search code, integer square root, exponential search <sup>\[extra\]</sup>

These were in the provisional version (from the prof’s blog
<https://pages.di.unipi.it/rossano/blog/2023/binarysearch/> and
`Binary_search_2025.pdf` p. 2–4); they were not covered in the lecture
of 05/10 nor, so far, in later ones. Kept here because the course page
links the blog for this date.

    fn binary_search<T: Ord>(arr: &[T], key: T) -> Option<usize> {
        let mut low = 0;
        let mut high = arr.len();

        while low < high {
            let middle = low + (high - low)/2;

            match key.cmp(&arr[middle]) {
                std::cmp::Ordering::Equal   => return Some(middle),
                std::cmp::Ordering::Less    => high = middle,
                std::cmp::Ordering::Greater => low = middle + 1,
            }
        }
        None
    }

- `low + (high - low)/2` instead of `(low + high)/2`: the latter can
  overflow. First occurrence: on `Equal` save `middle` and continue left
  (`l6::binary_search_first`).

- Integer square root: the last $x$ with $x^2\le v$ (`l6::sqrt`, with
  `checked_mul`).

- Exponential search: try $2^0,2^1,\dots$ until the predicate changes,
  then binary search in $[2^i,2^{i+1}]$: $\Theta(\log t)$
  (`l6::exponential_search`).

- Bug in the blog’s `select_intervals` (social distancing): it searches
  $d$ in $[1,l]$ with $l$ = *number of points*; with gaps the answer can
  be larger (intervals $[1,1],[4,5],[9,12],[14,16]$, $c=2$: $l=10$,
  answer 15). Fixed in `l6::select_intervals` (range = length of the
  line).
