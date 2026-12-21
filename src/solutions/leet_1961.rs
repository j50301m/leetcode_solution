struct Solution {}

impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let bytes = s.as_bytes();
        let mut start = 0;
        for word in words {
            if start == bytes.len() {
                break;
            }
            let w = word.as_bytes();

            if start + w.len() > bytes.len() || bytes[start..start + w.len()] != *w {
                return false;
            }
            start += w.len();
        }

        start == bytes.len()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let s: String = "iloveleetcode".to_string();
        let words: Vec<String> = vec![
            "i".to_string(),
            "love".to_string(),
            "leetcode".to_string(),
            "apples".to_string(),
        ];
        assert_eq!(Solution::is_prefix_string(s, words), true);
    }

    #[test]
    fn case2() {
        let s: String = "ccccccccc".to_string();
        let words: Vec<String> = vec!["c".to_string(), "cc".to_string()];
        assert_eq!(Solution::is_prefix_string(s, words), false);
    }
}
