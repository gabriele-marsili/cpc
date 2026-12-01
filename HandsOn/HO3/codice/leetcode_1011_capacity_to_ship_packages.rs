// LeetCode 1011 - Capacity To Ship Packages Within D Days. Written by Gabriele Marsili (accepted on LeetCode).
impl Solution {
    pub fn ship_within_days(weights: Vec<i32>, days: i32) -> i32 {
        let mut m = weights[0];
        let mut sum : i64 = 0;
        for &el in &weights {
            if el > m {m = el}
            sum += el as i64;
        }
        let mut low : i64 = m as i64;
        let mut high : i64 = sum;

        while low < high {
            let mut required_days = 1;
            let capacity = low + (high- low)/2;  
            let mut s : i64 = 0; 
            for &el in &weights{
                s += el as i64;
                if s > capacity {  
                    required_days += 1;
                    if required_days > days {
                        break
                    }
                    s = el as i64;                    
                }                                
            }

            if required_days <= days {high = capacity}
            else {
                low = capacity + 1
            }

        }

        low as i32
    }
}
