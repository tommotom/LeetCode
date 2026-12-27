impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut is_on = vec![false; 101];
        for b in bulbs {
            let i = b as usize;
            is_on[i] ^= true;
        }
        is_on.into_iter().enumerate().filter(|(i, on)| *on).map(|(i, _)| i as i32).collect()
    }
}
