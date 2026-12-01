struct Solution {}

impl Solution {
    pub fn min_speed_on_time(dist: Vec<i32>, hour: f64) -> i32 {
        let n = dist.len();
        if ((n - 1) as f64) >= hour {
            return -1;
        }

        let mut left = 1i32;
        let mut right = 10_000_000;
        while left < right {
            let mid = left + (right - left) / 2;
            let mut spent_h = 0;
            for d in dist[..n - 1].iter() {
                spent_h += d / mid;
                if d % mid != 0 {
                    spent_h += 1;
                }
            }
            let total_h = spent_h as f64 + dist[n - 1] as f64 / mid as f64;
            if total_h > hour {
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
        assert_eq!(Solution::min_speed_on_time(vec![1, 3, 2], 6.0), 1);
    }

    #[test]
    fn case2() {
        assert_eq!(Solution::min_speed_on_time(vec![1, 3, 2], 2.7), 3);
    }

    #[test]
    fn case3() {
        assert_eq!(Solution::min_speed_on_time(vec![1, 3, 2], 1.9), -1);
    }

    #[test]
    fn last_train_needs_huge_speed() {
        assert_eq!(
            Solution::min_speed_on_time(vec![1, 1, 100000], 2.01),
            10000000
        );
    }
}
