impl Solution {
    pub fn replace_digits(s: String) -> String {
        let mut s: Vec<char> = s.chars().collect();
        for i in (0..s.len()-1).step_by(2) {
            s[i+1] = (s[i].to_ascii_lowercase() as u8 + s[i+1].to_digit(10).unwrap() as u8) as char;
        }
        s.iter().collect()
    }
}
