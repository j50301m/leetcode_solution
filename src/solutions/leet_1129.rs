struct Solution {}

impl Solution {
    pub fn shortest_alternating_paths(
        n: i32,
        red_edges: Vec<Vec<i32>>,
        blue_edges: Vec<Vec<i32>>,
    ) -> Vec<i32> {
        let n = n as usize;
        let mut min_paths = vec![-1; n];
        let mut red_visited = vec![i32::MAX; n];
        let mut blue_visited = vec![i32::MAX; n];

        let mut red_graph = vec![Vec::new(); n];
        let mut blue_graph = vec![Vec::new(); n];
        for edge in red_edges {
            red_graph[edge[0] as usize].push(edge[1] as usize);
        }
        for edge in blue_edges {
            blue_graph[edge[0] as usize].push(edge[1] as usize);
        }

        Self::dfs(
            0,
            &red_graph,
            &blue_graph,
            true,
            0,
            &mut red_visited,
            &mut blue_visited,
            &mut min_paths,
        );

        Self::dfs(
            0,
            &red_graph,
            &blue_graph,
            false,
            0,
            &mut red_visited,
            &mut blue_visited,
            &mut min_paths,
        );

        min_paths
    }

    fn dfs<'a>(
        node: usize,
        red_graph: &[Vec<usize>],
        blue_graph: &[Vec<usize>],
        is_red: bool,
        cost: i32,
        red_visited: &'a mut [i32],
        blue_visited: &'a mut [i32],
        min_paths: &mut [i32],
    ) {
        if min_paths[node] == -1 {
            min_paths[node] = cost;
        } else {
            min_paths[node] = min_paths[node].min(cost);
        }

        let binding = vec![];
        if is_red {
            red_visited[node] = cost;
            for &next in blue_graph.get(node).unwrap_or(&binding) {
                let next_cost = cost + 1;
                if blue_visited[next] <= next_cost {
                    continue;
                }
                Self::dfs(
                    next,
                    red_graph,
                    blue_graph,
                    !is_red,
                    next_cost,
                    red_visited,
                    blue_visited,
                    min_paths,
                );
            }
        } else {
            blue_visited[node] = cost;
            for &next in red_graph.get(node).unwrap_or(&binding) {
                let next_cost = cost + 1;
                if red_visited[next] <= next_cost {
                    continue;
                }
                Self::dfs(
                    next,
                    red_graph,
                    blue_graph,
                    !is_red,
                    next_cost,
                    red_visited,
                    blue_visited,
                    min_paths,
                )
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let n: i32 = 3;
        let red_edges: Vec<Vec<i32>> = vec![vec![0, 1], vec![1, 2]];
        let blue_edges: Vec<Vec<i32>> = vec![];

        assert_eq!(
            Solution::shortest_alternating_paths(n, red_edges, blue_edges),
            vec![0, 1, -1]
        );
    }

    #[test]
    fn case2() {
        let n: i32 = 3;
        let red_edges: Vec<Vec<i32>> = vec![vec![0, 1]];
        let blue_edges: Vec<Vec<i32>> = vec![vec![2, 1]];

        assert_eq!(
            Solution::shortest_alternating_paths(n, red_edges, blue_edges),
            vec![0, 1, -1]
        );
    }
}
