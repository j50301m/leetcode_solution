struct Solution {}

impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut prefix = vec![1; n];
        for i in 1..n {
            if nums[i] >= nums[i - 1] {
                prefix[i] = prefix[i - 1] + 1;
            }
        }
        let mut suffix = vec![1; n];
        for i in (0..n - 1).rev() {
            if nums[i] <= nums[i + 1] {
                suffix[i] = suffix[i + 1] + 1;
            }
        }

        let mut max_len = 1;
        for i in 0..n {
            let mut temp = 1;
            if i > 0 && i < n - 1 && nums[i - 1] <= nums[i + 1] {
                temp = temp.max(prefix[i - 1] + 1 + suffix[i + 1]);
            }
            if i > 0 {
                temp = temp.max(prefix[i - 1] + 1);
            }
            if i < n - 1 {
                temp = temp.max(suffix[i + 1] + 1);
            }
            max_len = max_len.max(temp);
        }
        max_len
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let nums: Vec<i32> = vec![1, 2, 3, 1, 2];
        assert_eq!(Solution::longest_subarray(nums), 4);
    }

    #[test]
    fn case2() {
        let nums: Vec<i32> = vec![1, 2, 1, 3, 1, 2, 2, 2, 2];
        assert_eq!(Solution::longest_subarray(nums), 7);
    }

    #[test]
    fn case3() {
        let nums: Vec<i32> = vec![4, 0, 5];
        assert_eq!(Solution::longest_subarray(nums), 3);
    }
}
