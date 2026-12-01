"""Colored range query (distinct colors) — L17, 23/11/2026.

`distinct` is the prof's code, VERBATIM from the board pages (visible at the top of the board
while he discussed the 2-bit encodings, ~43:00-50:00; NOT explained yet: "next lecture").
`build_P`, `build_T`, `rmq` and the checks at the bottom are mine [claude], to make it runnable.
Run:  python3 prof/distinct.py
"""


# --- [claude] helpers -------------------------------------------------------
def build_P(A):
    """P[p] = previous position with the same color as A[p], or -1."""
    last, P = {}, []
    for p, c in enumerate(A):
        P.append(last.get(c, -1))
        last[c] = p
    return P


def build_T(P):
    """Sparse table on P: T[i][k] = position of the (leftmost) min of P[i .. i+2^k-1]."""
    n = len(P)
    T = [[i] for i in range(n)]
    k = 1
    while (1 << k) <= n:
        for i in range(n - (1 << k) + 1):
            x, y = T[i][k - 1], T[i + (1 << (k - 1))][k - 1]
            T[i].append(x if P[x] <= P[y] else y)
        k += 1
    return T


def rmq(P, T, l, r):
    k = (r - l + 1).bit_length() - 1
    x, y = T[l][k], T[r - (1 << k) + 1][k]
    return x if P[x] <= P[y] else y


# --- the prof's code (board) ------------------------------------------------
def distinct(A, P, T, i, j):
    out = []
    def report(l, r):
        if l > r:
            return
        m = rmq(P, T, l, r)
        if P[m] < i:                       # first occurrence in A[i..j]
            out.append(A[m])
            report(l, m - 1)
            report(m + 1, r)
    report(i, j)
    return out


if __name__ == "__main__":
    A = [2, 1, 1, 2, 2, 2, 1, 3]           # board example
    P = build_P(A)
    assert P == [-1, -1, 1, 0, 3, 4, 2, -1]
    T = build_T(P)
    print("Distinct(3, 6) =", distinct(A, P, T, 3, 6))   # {2, 1}
    import random
    for _ in range(2000):
        n = random.randint(1, 30)
        A = [random.randint(0, 5) for _ in range(n)]
        P, i = build_P(A), random.randrange(n)
        T, j = build_T(P), random.randrange(i, n)
        out = distinct(A, P, T, i, j)
        assert len(out) == len(set(out)) and set(out) == set(A[i:j + 1])
    print("ok: 2000 random checks")
