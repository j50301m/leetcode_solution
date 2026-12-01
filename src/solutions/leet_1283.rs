struct Solution {}

impl Solution {
    pub fn smallest_divisor(nums: Vec<i32>, threshold: i32) -> i32 {
        let &max = nums.iter().max().unwrap();
        let mut left = 1;
        let mut right = max;
        while left < right {
            let mid = left + (right - left) / 2;

            let mut divisor = 0;
            for num in nums.iter() {
                divisor += num / mid;
                if num % mid != 0 {
                    divisor += 1;
                }
            }

            if divisor > threshold {
                left = mid + 1;
            } else {
                right = mid;
            }
        }
        left
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(Solution::smallest_divisor(vec![1, 2, 5, 9], 6), 5);
    }
}
