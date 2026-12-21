struct Solution {}

impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let max_sum = Self::sum(&nums, |a, b| a <= b);
        let min_sum = Self::sum(&nums, |a, b| a >= b);
        max_sum - min_sum
    }

    fn sum(nums: &[i32], should_pop: fn(i32, i32) -> bool) -> i64 {
        let n = nums.len();
        let mut stack = Vec::new();
        let mut total = 0i64;

        for right in 0..=n {
            while let Some(&i) = stack.last() {
                if right < n && !should_pop(nums[i], nums[right]) {
                    break;
                }
                stack.pop();
                let left_count = stack.last().map_or(i + 1, |&left| i - left);
                let right_count = right - i;
                total += nums[i] as i64 * left_count as i64 * right_count as i64;
            }

            if right < n {
                stack.push(right);
            }
        }

        total
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn increasing() {
        assert_eq!(Solution::sub_array_ranges(vec![1, 2, 3]), 4);
    }

    #[test]
    fn repeated_maximum() {
        assert_eq!(Solution::sub_array_ranges(vec![1, 3, 3]), 4);
    }

    #[test]
    fn positive_and_negative_values() {
        assert_eq!(Solution::sub_array_ranges(vec![4, -2, -3, 4, 1]), 59);
    }

    #[test]
    fn single_element() {
        assert_eq!(Solution::sub_array_ranges(vec![7]), 0);
    }

    #[test]
    fn all_equal() {
        assert_eq!(Solution::sub_array_ranges(vec![5, 5, 5, 5]), 0);
    }

    #[test]
    fn tutorial_example() {
        let nums = vec![1, 3, 2];
        // 六個子陣列的最大值總和是 15，最小值總和是 10。
        assert_eq!(Solution::sum(&nums, |a, b| a <= b), 15);
        assert_eq!(Solution::sum(&nums, |a, b| a >= b), 10);
        assert_eq!(Solution::sub_array_ranges(nums), 5);
    }

    #[test]
    fn decreasing_flushes_stack_at_end() {
        let nums = vec![3, 2, 1];
        // 找最大值時，三個位置都會留到 right == n 才被取出。
        assert_eq!(Solution::sum(&nums, |a, b| a <= b), 3 * 3 + 2 * 2 + 1);
        assert_eq!(Solution::sub_array_ranges(nums), 4);
    }

    #[test]
    fn total_exceeds_i32() {
        let nums = vec![-1_000_000_000, 1_000_000_000, -1_000_000_000];
        assert_eq!(Solution::sub_array_ranges(nums), 6_000_000_000);
    }
}
