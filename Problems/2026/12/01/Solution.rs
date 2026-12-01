impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        fn gcd(mut a: u64, mut b: u64) -> u64 {
            while b != 0 {
                let r = a % b;
                a = b;
                b = r;
            }
            a
        }

        fn lcm(a: u64, b: u64) -> u64 {
            if a == 0 || b == 0 {
                return 0;
            }
            (a / gcd(a, b)) * b
        }

        let (a, b, c, n) = (a as u64, b as u64, c as u64, n as u64);
        let ab = lcm(a, b);
        let bc = lcm(b, c);
        let ca = lcm(c, a);
        let abc = lcm(ab, c);

        let (mut l, mut r) = (1, 1000000000000000000);
        while l < r {
            let m = l + (r - l) / 2;
            let count = m / a + m / b + m / c - m / ab - m / bc - m / ca + m / abc;
            if count < n {
                l = m + 1;
            } else {
                r = m;
            }
        }
        l as i32
    }
}
