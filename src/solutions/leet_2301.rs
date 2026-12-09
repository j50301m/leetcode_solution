struct Solution {}

impl Solution {
    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        let s = s.as_bytes();
        let sub = sub.as_bytes();
        let mut allowed = vec![vec![false; 128]; 128];
        for pair in mappings {
            let (row, col) = (pair[0] as usize, pair[1] as usize);
            allowed[row][col] = true;
        }

        for window in s.windows(sub.len()) {
            let mut is_valid = true;

            for i in 0..sub.len() {
                let old = sub[i] as usize;
                let target = window[i] as usize;

                if old != target && !allowed[old][target] {
                    is_valid = false;
                    break;
                }
            }

            if is_valid {
                return true;
            }
        }

        false
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let s: String = "fool3e7bar".to_string();
        let sub: String = "leet".to_string();
        let mappings: Vec<Vec<char>> = vec![vec!['e', '3'], vec!['t', '7'], vec!['t', '8']];
        assert_eq!(Solution::match_replacement(s, sub, mappings), true);
    }

    #[test]
    fn case2() {
        let s: String = "fooleetbar".to_string();
        let sub: String = "f00l".to_string();
        let mappings: Vec<Vec<char>> = vec![vec!['o', '0']];
        assert_eq!(Solution::match_replacement(s, sub, mappings), false);
    }

    #[test]
    fn case3() {
        let s: String = "Fool33tbaR".to_string();
        let sub: String = "leetd".to_string();
        let mappings: Vec<Vec<char>> = vec![
            vec!['e', '3'],
            vec!['t', '7'],
            vec!['t', '8'],
            vec!['d', 'b'],
            vec!['p', 'b'],
        ];
        assert_eq!(Solution::match_replacement(s, sub, mappings), true);
    }

    #[test]
    fn case4() {
        let s: String = "bbab".to_string();
        let sub: String = "bab".to_string();
        let mappings: Vec<Vec<char>> = vec![vec!['a', 'b']];
        assert_eq!(Solution::match_replacement(s, sub, mappings), true);
    }
}
