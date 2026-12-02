struct Solution {}

impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        let len = s.len();
        let bytes = s.as_bytes();
        let mut parents = (0..len).collect::<Vec<usize>>();
        for pair in pairs.iter() {
            let (a, b) = (pair[0] as usize, pair[1] as usize);
            Self::union(&mut parents, a, b);
        }
        let mut map = vec![Vec::new(); len];
        for node in 0..len {
            let root = Self::find_parent(&mut parents, node);
            map[root].push(bytes[node]);
        }

        for chars in map.iter_mut() {
            chars.sort_by(|a, b| b.cmp(a));
        }

        let mut ans = Vec::with_capacity(len);
        for root in parents {
            let char = map[root].pop().unwrap();
            ans.push(char as char);
        }

        ans.iter().collect::<String>()
    }

    fn union(parents: &mut [usize], a: usize, b: usize) {
        let root_a = Self::find_parent(parents, a);
        let root_b = Self::find_parent(parents, b);
        if root_a == root_b {
            return;
        }

        parents[root_b] = root_a;
    }

    fn find_parent(parents: &mut [usize], a: usize) -> usize {
        let p = parents[a];
        if p != a {
            let root = Self::find_parent(parents, p);
            parents[a] = root;
        }

        parents[a]
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(
            Solution::smallest_string_with_swaps("dcab".to_string(), vec![vec![0, 3], vec![1, 2]]),
            "bacd".to_string()
        );
    }

    #[test]
    fn case2() {
        assert_eq!(
            Solution::smallest_string_with_swaps(
                "dcab".to_string(),
                vec![vec![0, 3], vec![1, 2], vec![0, 2]]
            ),
            "abcd".to_string()
        );
    }
}
