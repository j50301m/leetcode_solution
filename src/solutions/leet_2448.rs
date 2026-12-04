struct Solution {}

impl Solution {
    pub fn min_cost(nums: Vec<i32>, cost: Vec<i32>) -> i64 {
        let mut nums = nums
            .into_iter()
            .zip(cost)
            .map(|(x, y)| (x as i64, y as i64))
            .collect::<Vec<_>>();
        nums.sort();
        let mut left = nums.first().unwrap().0;
        let mut right = nums.last().unwrap().0;

        while left < right {
            let mid = left + (right - left) / 2;

            let mut curr_cost = 0;
            let mut next_cost = 0;
            for &(i, cost) in nums.iter() {
                curr_cost += (mid - i).abs() * cost;
                next_cost += (mid + 1 - i).abs() * cost;
            }

            if curr_cost > next_cost {
                left = mid + 1;
            } else {
                right = mid;
            }
        }

        let mut ans = 0;
        for &(i, cost) in nums.iter() {
            ans += (left - i).abs() * cost;
        }

        ans
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case_1() {
        let nums = vec![1, 3, 5, 2];
        let cost = vec![2, 3, 1, 14];

        assert_eq!(Solution::min_cost(nums, cost), 8);
    }

    #[test]
    fn case_2() {
        let nums = vec![2, 2, 2, 2, 2];
        let cost = vec![4, 2, 8, 1, 3];

        assert_eq!(Solution::min_cost(nums, cost), 0);
    }

    #[test]
    fn case_target_is_largest_num() {
        // 全部變成 10：9 * 1 = 9
        let nums = vec![1, 10];
        let cost = vec![1, 5];

        assert_eq!(Solution::min_cost(nums, cost), 9);
    }

    #[test]
    fn case_large_values_need_i64() {
        // 全部變成 1：999_999 * 1_000_000
        let nums = vec![1, 1_000_000];
        let cost = vec![1_000_000, 1_000_000];

        assert_eq!(Solution::min_cost(nums, cost), 999_999_000_000);
    }
}
