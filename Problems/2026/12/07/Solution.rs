impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let n = hamsters.len();
        let hamsters: Vec<char> = hamsters.chars().collect();
        let mut ans = 0;
        let mut i = 0;
        while i < n {
            if hamsters[i] == 'H' {
                if i + 1 < n && hamsters[i + 1] == '.' {
                    ans += 1;
                    i += 2;
                }
                else if i >= 1 && hamsters[i - 1] == '.' {
                    ans += 1;
                }
                else {
                    return -1;
                }
            }
            i += 1;
        }
        ans
    }
}
