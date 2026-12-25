impl Solution {
    pub fn flip_lights(n: i32, presses: i32) -> i32 {
        let n = n.min(3) as usize;
        if presses == 0 {return 0;}
        if presses == 1 {return [2, 3, 4][n - 1];}
        if presses == 2 {return [2, 4, 7][n - 1];}
        [2, 4, 8][n - 1]
    }
}
