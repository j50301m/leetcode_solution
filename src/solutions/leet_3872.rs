struct Solution {}

impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut diff = vec![0; n];
        for i in 1..n {
            diff[i] = nums[i] - nums[i - 1];
        }

        let mut prefix = vec![1; n];
        for i in 2..n {
            if diff[i] == diff[i - 1] {
                prefix[i] = prefix[i - 1] + 1;
            }
        }

        let mut suffix = vec![1; n];
        for i in (1..n - 1).rev() {
            if diff[i] == diff[i + 1] {
                suffix[i] = suffix[i + 1] + 1;
            }
        }

        let mut max_len = 0;
        for i in 0..n {
            let mut temp = 1;
            if i >= 1 && i + 1 < n {
                let gap = nums[i + 1] - nums[i - 1];
                if gap % 2 == 0 {
                    let target_diff = gap / 2;
                    let mut merged = 2;
                    if i >= 2 && diff[i - 1] == target_diff {
                        merged += prefix[i - 1];
                    }
                    if i + 2 < n && diff[i + 2] == target_diff {
                        merged += suffix[i + 2];
                    }
                    temp = temp.max(merged);
                }
            }
            if i >= 2 {
                temp = temp.max(prefix[i - 1] + 1);
            }
            if i + 2 < n {
                temp = temp.max(suffix[i + 2] + 1);
            }
            max_len = max_len.max(temp);
        }

        max_len + 1
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let nums: Vec<i32> = vec![9, 7, 5, 10, 1];
        assert_eq!(Solution::longest_arithmetic(nums), 5);
    }

    #[test]
    fn case2() {
        let nums: Vec<i32> = vec![1, 2, 6, 7];
        assert_eq!(Solution::longest_arithmetic(nums), 3);
    }
}
