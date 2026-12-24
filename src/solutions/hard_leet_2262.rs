use std::collections::HashMap;

struct Solution {}

impl Solution {
    pub fn appeal_sum(s: String) -> i64 {
        let bytes = s.as_bytes();
        let n = s.len();
        let mut dp = vec![0i64; n + 1];
        let mut map = HashMap::new();
        for i in 0..n {
            let duplicate = map.get(&bytes[i]).map_or(0, |&v| (v + 1) as i64);
            dp[i + 1] = dp[i] + (i + 1) as i64 - duplicate;
            map.insert(bytes[i], i as i64);
        }

        dp.iter().sum()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let s: String = "abbca".to_string();
        assert_eq!(Solution::appeal_sum(s), 28);
    }
}
