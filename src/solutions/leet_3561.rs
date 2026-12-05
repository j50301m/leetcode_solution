struct Solution {}

impl Solution {
    pub fn resulting_string(s: String) -> String {
        let bytes = s.as_bytes();

        let mut stack: Vec<i32> = Vec::new();
        for &b in bytes.iter() {
            let idx = (b - b'a') as i32;
            let Some(&last) = stack.last() else {
                stack.push(idx);
                continue;
            };

            if (last + 1) % 26 == idx || (idx + 1) % 26 == last {
                stack.pop();
            } else {
                stack.push(idx);
            }
        }

        stack
            .into_iter()
            .map(|x| (x as u8 + b'a') as char)
            .collect::<String>()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(
            Solution::resulting_string("zadb".to_string()),
            "db".to_string()
        );
    }
}
