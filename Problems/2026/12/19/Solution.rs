impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let s: Vec<char> = s.chars().collect();
        let mut i = 0;
        for word in words {
            for w in word.chars() {
                if i == s.len() || s[i] != w {
                    return false;
                }
                i += 1;
            }
            if i == s.len() {
                break;
            }
        }
        i == s.len()
    }
}
