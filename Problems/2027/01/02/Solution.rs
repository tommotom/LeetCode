impl Solution {
    pub fn second_highest(s: String) -> i32 {
        let mut first = -1;
        let mut second = -1;
        for c in s.chars() {
            if c.is_numeric() {
                let d = c.to_digit(10).unwrap() as i32;
                if d > first {
                    second = first;
                    first = d;
                } else if d == first {
                    continue;
                } else if d > second {
                    second = d;
                }
            }
        }
        if second == i32::MAX {-1} else {second}
    }
}
