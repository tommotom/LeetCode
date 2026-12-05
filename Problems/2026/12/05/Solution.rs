impl Solution {
    pub fn resulting_string(s: String) -> String {
        fn is_adj(a: char, b: char) -> bool {
            if a < b {
                return is_adj(b, a);
            }
            let diff = a.to_ascii_lowercase() as u8 - b.to_ascii_lowercase() as u8;
            diff == 25 || diff == 1
        }

        let mut res = Vec::new();
        for c in s.chars() {
            if res.len() > 0 && is_adj(res[res.len()-1], c) {
                res.pop();
            } else {
                res.push(c);
            }
        }
        res.iter().collect()
    }
}
