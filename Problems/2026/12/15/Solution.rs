impl Solution {
    pub fn find_farmland(mut land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut ans = Vec::new();
        for r in 0..land.len() {
            for c in 0..land[0].len() {
                if land[r][c] == 1 {
                    let mut last_r = r;
                    let mut last_c = c;
                    for rr in r..land.len() {
                        if land[rr][c] == 0 {
                            break;
                        }
                        for cc in c..land[0].len() {
                            if land[rr][cc] == 0 {
                                break;
                            }
                            last_r = last_r.max(rr);
                            last_c = last_c.max(cc);
                            land[rr][cc] = 0;
                        }
                    }
                    ans.push(vec![r as i32, c as i32, last_r as i32, last_c as i32]);
                }
            }
        }
        ans
    }
}
