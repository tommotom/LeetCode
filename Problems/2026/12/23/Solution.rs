impl Solution {
    pub fn appeal_sum(s: String) -> i64 {
        let mut last = vec![-1; 26];
        let n = s.len();
        let s = s.as_bytes();
        let mut ans: i64 = 0;
        for i in 0..n {
            let c = (s[i] - b'a') as usize;
            ans += (i as i64 - last[c]) * (n as i64 - i as i64);
            last[c] = i as i64;
        }
        ans
    }
}
