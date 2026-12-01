struct Solution {}

impl Solution {
    pub fn split_array(nums: Vec<i32>, k: i32) -> i32 {
        let mut left = *nums.iter().max().unwrap();
        let mut right = nums.iter().sum::<i32>();
        while left < right {
            let mid = left + (right - left) / 2;

            let mut portion = 1;
            let mut sum = 0;
            for &num in nums.iter() {
                if sum + num > mid {
                    portion += 1;
                    sum = num;
                } else {
                    sum += num;
                }
            }

            if portion > k {
                left = mid + 1;
            } else {
                right = mid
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
        assert_eq!(Solution::split_array(vec![7, 2, 5, 10, 8], 2), 18);
    }

    #[test]
    fn case2() {
        assert_eq!(Solution::split_array(vec![1, 2, 3, 4, 5], 2), 9);
    }
}
