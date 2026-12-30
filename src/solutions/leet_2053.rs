use std::collections::HashMap;

struct Solution {}

impl Solution {
    pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
        let mut vec = vec![None; arr.len()];
        let mut map = HashMap::new();

        for (idx, s) in arr.iter().enumerate() {
            let Some(pos) = map.get(&s) else {
                map.insert(s, idx);
                vec[idx] = Some(s);
                continue;
            };

            vec[*pos] = None;
        }

        let result = vec.into_iter().filter_map(|x| x).collect::<Vec<&String>>();
        if k as usize > result.len() {
            return String::new();
        }

        result[(k - 1) as usize].to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let arr: Vec<String> = vec![
            "d".to_string(),
            "b".to_string(),
            "c".to_string(),
            "b".to_string(),
            "c".to_string(),
            "a".to_string(),
        ];
        let k: i32 = 2;
        assert_eq!(Solution::kth_distinct(arr, k), "a".to_string());
    }
}
