impl Solution {
    pub fn max_product(mut nums: Vec<i32>) -> i64 {
        nums.sort_by(|a, b| a.abs().cmp(&b.abs()));
        let n = nums.len();
        (nums[n-1] as i64 * nums[n-2] as i64 * 100000).abs()
    }
}
