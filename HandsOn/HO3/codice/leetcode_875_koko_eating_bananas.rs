// LeetCode 875 - Koko Eating Bananas. Written by Gabriele Marsili (accepted on LeetCode, 130/130).
impl Solution {
    pub fn min_eating_speed(piles: Vec<i32>, h: i32) -> i32 {
        let mut m = 0;
        for &el in &piles{
            if el > m {m = el}
        }        
               
        let mut low = 1;
        let mut high = m+1;
        
        
        while low < high {
            let key = low + (high-low)/2;            
            let mut s : i64 = 0;
            
            for &el in &piles {
                
                s+= ((el + key - 1) / key) as i64;
                if s > (h as i64) {break}
            }

            if s <= (h as i64) {high = key}
            else {
                low = key + 1
            }

        }
        
        low

    }
}
