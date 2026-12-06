use std::collections::HashMap;

struct Solution {}
impl Solution {
    pub fn valid_arrangement(pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut edges: HashMap<i32, Vec<i32>> = HashMap::new();
        let mut balances: HashMap<i32, i32> = HashMap::new(); // in-degree: -1, out-degree: +1from

        for pair in pairs.iter() {
            let (from, to) = (pair[0], pair[1]);
            edges.entry(from).or_insert(Vec::new()).push(to);
            *balances.entry(from).or_insert(0) -= 1;
            *balances.entry(to).or_insert(0) += 1;
        }

        let start = balances
            .iter()
            .find_map(|(&k, &v)| (v == -1).then_some(k))
            .unwrap_or(pairs[0][0]);

        let mut stack = Vec::new();
        let mut reverse_paths = Vec::new();
        stack.push(start);
        while let Some(&node) = stack.last() {
            if let Some(edge) = edges.get_mut(&node).and_then(Vec::pop) {
                stack.push(edge);
            } else {
                reverse_paths.push(node);
                stack.pop();
            }
        }

        reverse_paths.reverse();
        reverse_paths
            .windows(2)
            .map(|edge| vec![edge[0], edge[1]])
            .collect::<Vec<Vec<i32>>>()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn assert_valid(pairs: Vec<Vec<i32>>) {
        let mut expected = pairs.clone();
        let mut arrangement = Solution::valid_arrangement(pairs);
        for index in 1..arrangement.len() {
            assert_eq!(arrangement[index - 1][1], arrangement[index][0]);
        }
        expected.sort();
        arrangement.sort();
        assert_eq!(arrangement, expected);
    }

    #[test]
    fn case1() {
        assert_valid(vec![vec![5, 1], vec![4, 5], vec![11, 9], vec![9, 4]]);
    }

    #[test]
    fn case2() {
        assert_valid(vec![vec![1, 3], vec![3, 2], vec![2, 1]]);
    }

    #[test]
    fn case3() {
        assert_valid(vec![vec![1, 2], vec![1, 3], vec![2, 1]]);
    }
}
