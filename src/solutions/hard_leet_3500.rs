struct Solution {}

impl Solution {
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        let n = nums.len();
        let k = k as i64;
        let mut prefix_num = vec![0; n + 1];
        for i in 0..n {
            prefix_num[i + 1] = prefix_num[i] + nums[i] as i64;
        }
        let mut prefix_cost = vec![0; n + 1];
        for i in 0..n {
            prefix_cost[i + 1] = prefix_cost[i] + cost[i] as i64;
        }

        let mut dp = vec![i64::MAX; n + 1];
        dp[n] = 0;
        for i in (1..=n).rev() {
            let suffix_cost = prefix_cost[n] - prefix_cost[i - 1];

            for j in i..=n {
                let range_cost = prefix_cost[j] - prefix_cost[i - 1];
                let candidate = prefix_num[j] * range_cost + k * suffix_cost + dp[j];
                dp[i - 1] = dp[i - 1].min(candidate);
            }
        }

        dp[0]
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let nums: Vec<i32> = vec![3, 1, 4];
        let cost: Vec<i32> = vec![4, 6, 6];
        let k: i32 = 1;
        assert_eq!(Solution::minimum_cost(nums, cost, k), 110);
    }
}
