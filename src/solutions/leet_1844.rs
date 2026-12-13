struct Solution {}

impl Solution {
    pub fn replace_digits(s: String) -> String {
        let bytes = s.as_bytes();
        let n = s.len();
        let mut chars = Vec::with_capacity(n);

        for i in (0..n).step_by(2) {
            let c1 = bytes[i] as char;
            chars.push(c1);
            if i + 1 < n {
                let c2 = (bytes[i] + (bytes[i + 1] - b'0')) as char;
                chars.push(c2);
            }
        }

        chars.iter().collect()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let s: String = "a1c1e1".to_string();
        assert_eq!(Solution::replace_digits(s), "abcdef".to_string());
    }
}
