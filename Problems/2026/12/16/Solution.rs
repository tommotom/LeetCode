impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut ans: i32 = 1;
        let mut pre: i32 = 0;
        let mut l: usize = 0;
        while l < n {
            let mut r = l;
            while r + 1 < n && nums[r] <= nums[r + 1] {
                r += 1;
            }
            let length = (r - l + 1) as i32;
            ans = ans.max((n as i32).min(length + 1));
            if l > 0
                && (pre == 1
                    || length == 1
                    || nums[l - 2] <= nums[l]
                    || nums[l - 1] <= nums[l + 1])
            {
                ans = ans.max(pre + length);
            }
            pre = length;
            l = r + 1;
        }
        ans
    }
}
