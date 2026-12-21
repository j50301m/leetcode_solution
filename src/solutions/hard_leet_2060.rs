use std::collections::HashSet;

struct Solution {}

impl Solution {
    pub fn possibly_equals(s1: String, s2: String) -> bool {
        let mut memo = HashSet::new();
        Self::dfs(s1.as_bytes(), s2.as_bytes(), 0, 0, 0, &mut memo)
    }

    fn dfs(
        s1: &[u8],
        s2: &[u8],
        i: usize,
        j: usize,
        diff: i32,
        memo: &mut HashSet<(usize, usize, i32)>,
    ) -> bool {
        if memo.contains(&(i, j, diff)) {
            return false;
        }
        if i == s1.len() && j == s2.len() {
            return diff == 0;
        }

        let is_match = if diff <= 0 && i < s1.len() && s1[i].is_ascii_digit() {
            Self::get_options(s1, i)
                .into_iter()
                .any(|(next_i, len)| Self::dfs(s1, s2, next_i, j, diff + len, memo))
        } else if diff >= 0 && j < s2.len() && s2[j].is_ascii_digit() {
            Self::get_options(s2, j)
                .into_iter()
                .any(|(next_j, len)| Self::dfs(s1, s2, i, next_j, diff - len, memo))
        } else if diff > 0 {
            j < s2.len() && Self::dfs(s1, s2, i, j + 1, diff - 1, memo)
        } else if diff < 0 {
            i < s1.len() && Self::dfs(s1, s2, i + 1, j, diff + 1, memo)
        } else {
            i < s1.len()
                && j < s2.len()
                && s1[i] == s2[j]
                && Self::dfs(s1, s2, i + 1, j + 1, 0, memo)
        };
        if is_match {
            return true;
        }

        memo.insert((i, j, diff));
        false
    }

    fn get_options(s: &[u8], start: usize) -> Vec<(usize, i32)> {
        let mut options = Vec::new();
        let mut len = 0;
        for i in start..s.len() {
            if !s[i].is_ascii_digit() {
                break;
            }
            len = len * 10 + (s[i] - b'0') as i32;
            options.push((i + 1, len));
        }
        options
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    fn check(a: &str, b: &str, expected: bool) {
        for (x, y) in [(a, b), (b, a)] {
            assert_eq!(
                Solution::possibly_equals(x.into(), y.into()),
                expected,
                "{x} vs {y}"
            );
        }
    }

    #[test]
    fn problem_examples() {
        check("internationalization", "i18n", true);
        check("l123e", "44", true);
        check("a5b", "c5b", false);
    }

    #[test]
    fn align_before_comparing_letters() {
        check("3a", "2ba", true);
        check("3a", "2bb", false);
        check("2a", "1b", false);
    }

    #[test]
    fn split_and_backtrack() {
        check("12a", "2ba", true);
        check("12a", "2bb", false);
        check("12a", "9bbbba", false);
        check("12a", "9bbba", true);
        check("112", "13", true); // 11 + 2
        check("123", "24", true); // 1 + 23
        check("123", "15", true); // 12 + 3
    }

    #[test]
    fn finish_with_or_without_unmatched_positions() {
        check("1", "a", true);
        check("2", "a", false);
        check("a", "aa", false);
        check("a", "a", true);
        check("999", "999", true);
        check("999", "998", false);
    }
}
