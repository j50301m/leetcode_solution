struct Solution {}

impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let nums = nums.into_iter().map(|x| x as i64).collect::<Vec<i64>>();

        let mut prefix_sum = vec![0; nums.len() + 1];
        for i in 0..nums.len() {
            prefix_sum[i + 1] = prefix_sum[i] + nums[i];
        }

        let mut min_cost = i64::MAX;
        let mut index = nums.len();

        for i in 1..prefix_sum.len() {
            let prefix_avg = prefix_sum[i] / i as i64;
            let suffix_avg = (prefix_sum[prefix_sum.len() - 1] - prefix_sum[i])
                / (prefix_sum.len() - 1 - i).max(1) as i64;

            let diff_avg = (prefix_avg - suffix_avg).abs();
            if diff_avg < min_cost {
                min_cost = diff_avg;
                index = i;
            }
        }

        (index - 1) as i32
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(
            Solution::minimum_average_difference(vec![2, 5, 3, 9, 5, 3],),
            3
        );
    }
}
