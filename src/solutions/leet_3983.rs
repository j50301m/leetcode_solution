struct Solution {}

impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        let s = s.as_bytes();
        let t = t.as_bytes();
        if s.len() > t.len() {
            return false;
        }

        let mut left = vec![t.len(); s.len() + 1];
        let mut left_idx = 0;
        left[0] = 0;
        for (i, &b) in s.iter().enumerate() {
            if let Some(pos) =
                t[left_idx..]
                    .iter()
                    .enumerate()
                    .find_map(|(j, &x)| if x == b { Some(j) } else { None })
            {
                left_idx += pos + 1;
                left[i + 1] = left_idx;
            } else {
                break;
            }
        }

        let mut right = vec![0; s.len() + 1];
        let mut right_idx = t.len();
        right[s.len()] = t.len();
        for i in (0..s.len()).rev() {
            let b = s[i];
            if let Some(pos) = t[..right_idx].iter().rev().enumerate().find_map(|(j, &x)| {
                if x == b {
                    Some(j)
                } else {
                    None
                }
            }) {
                right_idx -= pos + 1;
                right[i] = right_idx;
            } else {
                break;
            }
        }

        for i in 0..s.len() {
            let l = left[i];
            let r = right[i + 1];
            if l < r {
                return true;
            }
        }
        false
    }

    pub fn can_make_subsequence_new(s: String, t: String) -> bool {
        let s = s.as_bytes();
        let t = t.as_bytes();
        if s.len() > t.len() {
            return false;
        }

        let mut left = vec![t.len(); s.len() + 1];
        left[0] = 0;
        // Each find consumes elements through the match, so the next search resumes after it.
        let mut from_left = t.iter().enumerate();
        for (i, &letter) in s.iter().enumerate() {
            let Some((position, _)) = from_left.find(|&(_, &candidate)| candidate == letter) else {
                break;
            };
            left[i + 1] = position + 1;
        }

        let mut right = vec![0; s.len() + 1];
        right[s.len()] = t.len();
        // Enumerate before reversing so each position is an index into t.
        let mut from_right = t.iter().enumerate().rev();
        for (i, &letter) in s.iter().enumerate().rev() {
            let Some((position, _)) = from_right.find(|&(_, &candidate)| candidate == letter)
            else {
                break;
            };
            right[i] = position;
        }

        left[..s.len()]
            .iter()
            .zip(&right[1..])
            .any(|(left_idx, right_idx)| left_idx < right_idx)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let s: String = "cat".to_string();
        let t: String = "chat".to_string();
        assert_eq!(Solution::can_make_subsequence(s, t), true);
    }

    #[test]
    fn case2() {
        let s: String = "plane".to_string();
        let t: String = "apple".to_string();
        assert_eq!(Solution::can_make_subsequence(s, t), false);
    }

    #[test]
    fn replacement_requires_a_remaining_character_in_t() {
        assert_eq!(
            Solution::can_make_subsequence("ba".into(), "ab".into()),
            false
        );
    }

    #[test]
    fn can_replace_a_character_that_has_an_exact_match() {
        assert_eq!(
            Solution::can_make_subsequence("aab".into(), "bab".into()),
            true
        );
    }

    #[test]
    fn iterator_version_checks_the_gap_between_prefix_and_suffix() {
        assert!(Solution::can_make_subsequence_new(
            "abc".into(),
            "aaxcc".into()
        ));
        assert!(!Solution::can_make_subsequence_new(
            "abc".into(),
            "bcxa".into()
        ));
    }
}
