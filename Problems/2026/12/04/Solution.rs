impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let mut s: Vec<char> = s.chars().collect();
        let n = s.len();
        for i in 0..((n+1)/2) {
            if s[i] == s[n-i-1] {
                return i as i32;
            }
        }
        -1
    }
}
