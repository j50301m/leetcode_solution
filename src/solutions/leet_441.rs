struct Solution {}

impl Solution {
    pub fn arrange_coins(n: i32) -> i32 {
        let n = n as i64;
        let mut left = 0;
        let mut right = n;

        while left < right {
            let mid = left + (right - left) / 2 + 1;
            let total = (mid + 1) * mid / 2;
            if total <= n {
                left = mid;
            } else {
                right = mid - 1;
            }
        }
        left as i32
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(Solution::arrange_coins(1804289383), 60070);
    }
}
