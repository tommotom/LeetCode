impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let n = nums.len();
        let mut ans = 0;
        for l in 0..n {
            let mut min = nums[l];
            let mut max = nums[l];
            for r in l..n {
                max = max.max(nums[r]);
                min = min.min(nums[r]);
                ans += (max - min) as i64;
            }
        }
        ans
    }
}
