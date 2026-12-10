use std::collections::HashMap;

impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut map = HashMap::new();
        for (i, &num) in nums.iter().enumerate() {
            map.insert(num, i);
        }
        for ope in operations {
            let (a, b) = (ope[0], ope[1]);
            let i = *map.get(&a).unwrap();
            map.remove(&a);
            nums[i] = b;
            map.insert(b, i);
        }
        nums
    }
}
