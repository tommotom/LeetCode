impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len() as i32;
        let mut intervals = Vec::new();
        for (i, l) in lights.into_iter().enumerate() {
            if l > 0 {
                intervals.push((0.max(i as i32 - l), (n-1).min(i as i32 + l)));
            }
        }
        intervals.sort();
        let mut i = 0;
        let mut j = 0;
        let mut ans = 0;
        while i < n {
            while j < intervals.len() && intervals[j].1 < i as i32 {
                j += 1;
            }
            if j < intervals.len() && intervals[j].0 <= i as i32 && i as i32 <= intervals[j].1 {
                i += 1;
            } else {
                ans += 1;
                i += 3;
            }
        }
        println!("{:?}", intervals);
        ans
    }
}
