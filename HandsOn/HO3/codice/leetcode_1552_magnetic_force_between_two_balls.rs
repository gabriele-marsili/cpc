// LeetCode 1552 - Magnetic Force Between Two Balls. Written by Gabriele Marsili (accepted on LeetCode).
impl Solution {
    pub fn max_distance(mut position: Vec<i32>, m: i32) -> i32 {
        position.sort_unstable();
        let mut low = 1;
        let mut high = position[position.len()-1] - position[0];

        while low < high {
            let mut inserted = 1;
            let mut d = low + (high - low +1) / 2;            
            let mut last_pos = position[0];
            for &pos in &position[1..]{                

                if (pos-last_pos).abs() >= d {
                    inserted += 1;
                    if inserted == m {break}
                    last_pos = pos;
                }
            }

            if inserted >= m {low = d}
            else {high = d-1}
        }

        low
    }
}
