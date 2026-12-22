struct Solution {}

impl Solution {
    pub fn can_see_persons_count(heights: Vec<i32>) -> Vec<i32> {
        let n = heights.len();
        let mut stack = Vec::new();
        let mut results = vec![0; n];
        for r in 0..n {
            while let Some(&i) = stack.last() {
                results[i] += 1;

                if heights[i] > heights[r] {
                    break;
                }

                stack.pop();
            }
            stack.push(r);
        }
        results
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let heights: Vec<i32> = vec![10, 6, 8, 5, 11, 9];
        assert_eq!(
            Solution::can_see_persons_count(heights),
            vec![3, 1, 2, 1, 1, 0]
        );
    }

    #[test]
    fn case2() {
        let heights: Vec<i32> = vec![5, 1, 2, 3, 10];
        assert_eq!(
            Solution::can_see_persons_count(heights),
            vec![4, 1, 1, 1, 0]
        );
    }

    #[test]
    fn case3() {
        let heights: Vec<i32> = vec![4, 3, 2, 1];
        assert_eq!(Solution::can_see_persons_count(heights), vec![1, 1, 1, 0]);
    }
}
