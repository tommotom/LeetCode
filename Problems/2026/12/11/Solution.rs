impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        let (s, t) = (s.as_bytes(), t.as_bytes());
        let (n, m) = (s.len(), t.len());
        if n == 0 { return true; }
        if n > m { return false; }

        let mut left = vec![usize::MAX; n + 1];
        left[0] = 0;
        let mut j = 0;
        for i in 0..n {
            while j < m && t[j] != s[i] { j += 1; }
            if j == m { break; }
            j += 1;
            left[i + 1] = j;
        }

        let mut right = vec![-1i64; n + 1];
        right[n] = m as i64;
        let mut j = m as i64;
        for i in (0..n).rev() {
            j -= 1;
            while j >= 0 && t[j as usize] != s[i] { j -= 1; }
            if j < 0 { break; }
            right[i] = j;
        }

        (0..n).any(|i| left[i] != usize::MAX && right[i + 1] >= 0 && (left[i] as i64) < right[i + 1])
    }
}
