use std::collections::{HashMap, HashSet};

struct Solution {}

impl Solution {
    pub fn check_ways(pairs: Vec<Vec<i32>>) -> i32 {
        let mut map = HashMap::new();
        for pair in pairs.iter() {
            let (a, b) = (pair[0], pair[1]);
            map.entry(a).or_insert(HashSet::new()).insert(b);
            map.entry(b).or_insert(HashSet::new()).insert(a);
        }

        Self::dfs(&mut map)
    }

    fn dfs(graph: &mut HashMap<i32, HashSet<i32>>) -> i32 {
        let roots = graph
            .iter()
            .filter(|(_, neighbors)| neighbors.len() == graph.len() - 1)
            .map(|(&node, _)| node)
            .collect::<Vec<i32>>();

        if roots.is_empty() {
            return 0;
        }

        let mut ways = if roots.len() > 1 { 2 } else { 1 };

        for root in roots {
            graph.remove(&root);

            for neighbors in graph.values_mut() {
                neighbors.remove(&root);
            }
        }

        while let Some(&key) = graph.keys().next() {
            let mut component = HashMap::new();
            let mut stack = vec![key];

            while let Some(node) = stack.pop() {
                if let Some(neighbors) = graph.remove(&node) {
                    stack.extend(neighbors.iter().copied());
                    component.insert(node, neighbors);
                }
            }

            match Self::dfs(&mut component) {
                0 => return 0,
                2 => ways = 2,
                _ => {}
            }
        }

        ways
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let pairs: Vec<Vec<i32>> = vec![vec![1, 2], vec![2, 3], vec![1, 3]];
        assert_eq!(Solution::check_ways(pairs), 2);
    }

    #[test]
    fn case2() {
        let pairs: Vec<Vec<i32>> = vec![vec![1, 2], vec![2, 3], vec![2, 4], vec![1, 5]];
        assert_eq!(Solution::check_ways(pairs), 0);
    }

    #[test]
    fn case3() {
        let pairs: Vec<Vec<i32>> = vec![vec![1, 2], vec![2, 3]];
        assert_eq!(Solution::check_ways(pairs), 1);
    }

    #[test]
    fn case4() {
        let pairs: Vec<Vec<i32>> = vec![
            vec![1, 5],
            vec![1, 3],
            vec![2, 3],
            vec![2, 4],
            vec![3, 5],
            vec![3, 4],
        ];
        assert_eq!(Solution::check_ways(pairs), 2);
    }
}
