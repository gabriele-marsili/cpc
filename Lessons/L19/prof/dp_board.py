# Codice Python del prof, VERBATIM dalle pagine della lavagna di L19 (30/11/2026, recording L_19.MP4,
# 5:40 Fib, 23:00 FibMemo, 36:00 FibBU, 88:40 rod). Solo i commenti "# [claude]" e il main sono aggiunti.
# Eseguibile: python3 dp_board.py


def Fib(n):
    if n == 0:
        return 0
    if n == 1:
        return 1
    return Fib(n - 1) + Fib(n - 2)


n = 10  # [claude] sulla lavagna: FibMemo(10, M), "the array M at the end, and the calls"
M = [None] * (n + 1)

def FibMemo(n, M):
    if n == 0:
        return 0
    if n == 1:
        return 1
    if M[n] is None:
        M[n] = FibMemo(n - 1, M) + FibMemo(n - 2, M)
    return M[n]


def FibBU(n):
    M = [0] * (n + 1)
    if n >= 1:
        M[1] = 1
    for i in range(2, n + 1):
        M[i] = M[i - 1] + M[i - 2]
    return M[n]


def rod(p, n):
    R = [0] * (n + 1)
    for i in range(1, n + 1):
        for l in range(1, i + 1):
            R[i] = max(R[i], R[i - l] + p[l])
    return R[n]


if __name__ == "__main__":
    print([Fib(i) for i in range(11)])          # 0 1 1 2 3 5 8 13 21 34 55
    print(FibMemo(10, M), M)                     # M[0], M[1] restano None: i casi base non si salvano
    print(FibBU(10), FibBU(0), FibBU(1))
    p = [0, 1, 5, 8, 9, 10, 17, 17, 20]          # [claude] p[0] = 0: il codice usa p[l] con l da 1
    print([rod(p, i) for i in range(9)])        # 0 1 5 8 10 13 17 18 22
