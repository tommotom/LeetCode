impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let mut count = vec![0; 26];
        for c in s.chars() {
            let i = c.to_ascii_lowercase() as usize - 'a'.to_ascii_lowercase() as usize;
            count[i] += 1;
        }
        let mut count: Vec<i32> = count.into_iter().filter(|&c| c > 0).collect();
        count.sort();
        let k = k as usize;
        let delete = count.len().max(k) - k;
        count.iter().take(delete).sum()
    }
}
