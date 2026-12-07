struct Solution {}

impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let bytes = hamsters.as_bytes();
        let mut last_bucket: Option<usize> = None;
        let mut count = 0;

        for (i, &cell) in bytes.iter().enumerate() {
            if cell != b'H' || last_bucket.map(|pos| pos + 1) == Some(i) {
                continue;
            }

            let bucket = if bytes.get(i + 1) == Some(&b'.') {
                i + 1
            } else if i > 0 && bytes.get(i - 1) == Some(&b'.') {
                i - 1
            } else {
                return -1;
            };

            last_bucket = Some(bucket);
            count += 1;
        }
        count
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(Solution::minimum_buckets("H..H".to_string()), 2);
    }

    #[test]
    fn case2() {
        assert_eq!(Solution::minimum_buckets(".H.H.".to_string()), 1);
    }

    #[test]
    fn case3() {
        assert_eq!(Solution::minimum_buckets(".HHH.".to_string()), -1);
    }
}
