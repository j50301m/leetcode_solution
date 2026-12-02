struct Solution {}

impl Solution {
    pub fn maximize_sweetness(sweetness: Vec<i32>, k: i32) -> i32 {
        let mut left = 1;
        let mut right = sweetness.iter().sum();

        while left < right {
            let mid = left + (right - left) / 2;
            let mut sum = 0;
            let mut portion = 0;
            for s in sweetness.iter() {
                sum += s;
                if sum > mid {
                    portion += 1;
                    sum = 0;
                }
            }

            if portion >= k + 1 {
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
        assert_eq!(
            Solution::maximize_sweetness(vec![1, 2, 3, 4, 5, 6, 7, 8, 9], 5),
            6
        );
    }

    #[test]
    fn case2() {
        assert_eq!(
            Solution::maximize_sweetness(
                vec![90670, 55382, 95298, 95795, 73204, 41464, 18675, 30104, 47442, 55307],
                6
            ),
            55382
        );
    }
}
