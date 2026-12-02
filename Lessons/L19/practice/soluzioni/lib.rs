//! Soluzioni (Claude) degli esercizi L19. NON è compilato: copialo al posto di src/lib.rs solo per controllare.
type Mat = [[u64; 2]; 2];

fn mul(x: &Mat, y: &Mat, m: u64) -> Mat {
    let mut z = [[0u64; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            let mut s = 0u128;
            for k in 0..2 {
                s += x[i][k] as u128 * y[k][j] as u128;
            }
            z[i][j] = (s % m as u128) as u64;
        }
    }
    z
}

pub fn e78_fib_mod(n: u64, m: u64) -> u64 {
    let mut res: Mat = [[1 % m, 0], [0, 1 % m]];
    let mut a: Mat = [[1 % m, 1 % m], [1 % m, 0]];
    let mut e = n;
    while e > 0 {
        if e & 1 == 1 {
            res = mul(&res, &a, m);
        }
        a = mul(&a, &a, m);
        e >>= 1;
    }
    res[0][1]
}

pub fn e79_no_two_zeros(n: usize) -> u64 {
    // M(0) = 1, M(1) = 2, M(n) = M(n-1) + M(n-2)
    let (mut a, mut b) = (1u64, 2u64);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}

pub fn e79_domino(n: usize) -> u64 {
    // W(0) = 1, W(1) = 1, W(n) = W(n-1) + W(n-2)
    let (mut a, mut b) = (1u64, 1u64);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}

pub fn e80_rod_with_cuts(p: &[u64], n: usize) -> (u64, Vec<usize>) {
    let mut r = vec![0u64; n + 1];
    let mut last = vec![0usize; n + 1];
    for i in 1..=n {
        for l in 1..=i {
            if last[i] == 0 || r[i - l] + p[l] > r[i] {
                r[i] = r[i - l] + p[l];
                last[i] = l;
            }
        }
    }
    let (mut i, mut cuts) = (n, Vec::new());
    while i > 0 {
        cuts.push(last[i]);
        i -= last[i];
    }
    (r[n], cuts)
}

// Nodi 0..=n = "quanta sbarra ho già tagliato"; arco u -> u + l con peso p[l] = vendo un pezzo lungo l.
// Un cammino 0 -> n è un modo di tagliare; il più lungo è il ricavo massimo. Θ(n^2) archi: è la stessa
// complessità della DP, e "migliorare la DP" = togliere archi senza guardarli.
pub fn e81_rod_dag(p: &[u64], n: usize) -> Vec<Vec<(usize, i64)>> {
    (0..=n).map(|u| (1..=n - u).map(|l| (u + l, p[l] as i64)).collect()).collect()
}

pub fn e81_longest(adj: &[Vec<(usize, i64)>]) -> Vec<i64> {
    let mut d = vec![i64::MIN; adj.len()];
    if !d.is_empty() {
        d[0] = 0;
    }
    for u in 0..adj.len() {
        if d[u] == i64::MIN {
            continue;
        }
        for &(v, c) in &adj[u] {
            d[v] = d[v].max(d[u] + c);
        }
    }
    d
}

// R(i) = max(R(i-1), R(i-2) + r[i]): o salto la casa i, o la rapino e la i-1 no.
// Sul DAG: nodi = case, archi i -> j per ogni j >= i + 2 col peso r[j]; ma gli archi con j >= i + 4
// non servono mai (fermarsi anche in i + 2 è sempre meglio o uguale), quindi bastano i -> i+2, i -> i+3: Θ(n).
pub fn e82_robber(r: &[u64]) -> u64 {
    let (mut skip, mut take) = (0u64, 0u64); // migliore senza / con l'ultima casa considerata
    for &x in r {
        (skip, take) = (skip.max(take), skip + x);
    }
    skip.max(take)
}
