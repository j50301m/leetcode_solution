use std::collections::BTreeSet;

struct Solution {}

impl Solution {
    pub fn second_highest(s: String) -> i32 {
        let bytes = s.as_bytes();
        let mut nums = BTreeSet::new();
        for &b in bytes.iter() {
            if b.is_ascii_digit() {
                nums.insert((b - b'0') as i32);
            }
        }

        nums.into_iter().nth_back(1).unwrap_or(-1)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let s: String = "dfa12321afd".to_string();
        assert_eq!(Solution::second_highest(s), 2);
    }
}
