impl Solution {
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        let n = nums.len();
        let k = i64::from(k);
        let mut s = vec![0_i64; n + 1];
        let mut c = vec![0_i64; n + 1];
        for i in 0..n {
            s[i + 1] = s[i] + i64::from(nums[i]);
            c[i + 1] = c[i] + i64::from(cost[i]);
        }

        let mut f = vec![i64::MAX; n + 1];
        f[0] = 0;
        for i in 1..=n {
            for j in 0..i {
                let val = f[j] + s[i] * (c[i] - c[j]) + k * (c[n] - c[j]);
                f[i] = f[i].min(val);
            }
        }
        f[n]
    }
}
