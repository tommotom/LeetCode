impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let nums: Vec<i64> = nums.iter().map(|&x| x as i64).collect();
        let n = nums.len() as i64;
        let mut last: i64 = nums.iter().sum();
        let mut first = 0;
        let mut min: i64 = i64::MAX;
        let mut ans = 0;
        for i in 0..nums.len() {
            first += nums[i];
            last -= nums[i];
            let first_avg: i64 = first / (i as i64 + 1);
            let last_avg: i64 = if i as i64 == n - 1 {0} else {last / (n - i as i64 - 1)};
            let diff = (first_avg - last_avg).abs();
            if min > diff {
                min = diff;
                ans = i;
            }
        }
        ans as i32
    }
}
