# Hands-On 3 - Code for section 2 ("Other problems solved by binary search")

| Problem | File | Author |
|---|---|---|
| LeetCode 875 - Koko Eating Bananas | `leetcode_875_koko_eating_bananas.rs` | Gabriele Marsili (accepted on LeetCode) |
| LeetCode 1011 - Capacity To Ship Packages Within D Days | `leetcode_1011_capacity_to_ship_packages.rs` | Gabriele Marsili (accepted on LeetCode) |
| LeetCode 1552 - Magnetic Force Between Two Balls | `leetcode_1552_magnetic_force_between_two_balls.rs` | Gabriele Marsili (accepted on LeetCode) |
| Codeforces 1201C - Maximum Median | `codeforces_1201C_maximum_median/` | Claude (AI), reviewed by Gabriele Marsili |

The LeetCode files contain only the `Solution` implementation, as submitted on LeetCode.
The Codeforces solution is a Cargo project that reads the input from stdin:

    cd codeforces_1201C_maximum_median
    echo "3 2
    1 3 5" | cargo run --release      # prints 5
    cargo test                        # official examples and a brute-force check
