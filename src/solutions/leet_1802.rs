struct Solution {}

impl Solution {
    pub fn max_value(n: i32, index: i32, max_sum: i32) -> i32 {
        // [2,3,2,2,1,1]
        let index = index as i64;
        let n = n as i64;
        let max_sum = max_sum as i64;
        let mut left = 1i64;
        let mut right = max_sum as i64;

        while left < right {
            let mid = left + (right - left + 1) / 2;

            // [0..index)
            let left_sum = if mid - index < 1 {
                (mid - 1) * mid / 2 + index - mid + 1
            } else {
                index * mid - index * (index + 1) / 2
            };
            // [index..n)
            let right_sum = if mid - (n - index) < 1 {
                (mid + 1) * mid / 2 + n - index - mid
            } else {
                (n - index) * mid - (n - index - 1) * (n - index) / 2
            };
            let sum = left_sum + right_sum;

            if sum <= max_sum {
                left = mid;
            } else {
                right = mid - 1;
            }
        }

        left as i32
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(Solution::max_value(4, 2, 6), 2);
    }

    #[test]
    fn case2() {
        assert_eq!(Solution::max_value(6, 1, 10), 3);
    }
}
