struct Solution {}

impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        let (a, b, c, n) = (a as i64, b as i64, c as i64, n as i64);
        let all_lcm = Self::lcm(Self::lcm(a, b), c);
        let base_ugly = Self::ugly_count(a, b, c, all_lcm);
        let mut left = if n / base_ugly == 0 {
            1
        } else {
            n / base_ugly * all_lcm
        };
        let mut right = if n / base_ugly == 0 {
            all_lcm
        } else {
            (n / base_ugly + 1) * all_lcm
        };

        while left < right {
            let mid = left + (right - left) / 2;
            let count = Self::ugly_count(a, b, c, mid);

            if count < n {
                left = mid + 1;
            } else {
                right = mid;
            }
        }

        left as i32
    }

    fn ugly_count(a: i64, b: i64, c: i64, r: i64) -> i64 {
        r / a + r / b + r / c - r / Self::lcm(a, b) - r / Self::lcm(b, c) - r / Self::lcm(a, c)
            + r / Self::lcm(Self::lcm(a, b), c)
    }

    fn lcm(a: i64, b: i64) -> i64 {
        a * b / Self::gcd(a, b)
    }

    fn gcd(mut a: i64, mut b: i64) -> i64 {
        while b != 0 {
            let temp = a % b;
            a = b;
            b = temp;
        }
        a
    }
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn case1() {
        assert_eq!(Solution::nth_ugly_number(3, 2, 3, 5), 4);
    }
}
