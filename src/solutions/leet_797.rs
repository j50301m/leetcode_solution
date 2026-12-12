struct Solution {}

impl Solution {
    pub fn all_paths_source_target(graph: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut result = Vec::new();
        let mut paths = vec![0];
        Self::dfs(0, &graph, &mut paths, &mut result);

        result
    }

    fn dfs(node: i32, graph: &Vec<Vec<i32>>, paths: &mut Vec<i32>, result: &mut Vec<Vec<i32>>) {
        if node as usize == graph.len() - 1 {
            result.push(paths.to_vec());
            return;
        }

        for &next in graph[node as usize].iter() {
            paths.push(next);
            Self::dfs(next, graph, paths, result);
            paths.pop();
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let graph: Vec<Vec<i32>> = vec![vec![1, 2], vec![3], vec![3], vec![]];
        assert_eq!(
            Solution::all_paths_source_target(graph),
            vec![vec![0, 1, 3], vec![0, 2, 3]]
        )
    }
}
