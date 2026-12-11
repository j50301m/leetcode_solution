struct Solution {}

#[derive(Clone, Copy)]
enum NodeState {
    Unvisited,
    Visiting,
    Safe,
    Unsafe,
}

impl Solution {
    pub fn eventual_safe_nodes(graph: Vec<Vec<i32>>) -> Vec<i32> {
        let mut states = vec![NodeState::Unvisited; graph.len()];
        let mut result = Vec::new();
        for node in 0..graph.len() {
            if Self::dfs(node, &graph, &mut states) {
                result.push(node as i32);
            }
        }

        result
    }
    fn dfs(node: usize, graph: &[Vec<i32>], states: &mut Vec<NodeState>) -> bool {
        match states[node] {
            NodeState::Safe => return true,
            NodeState::Visiting | NodeState::Unsafe => return false,
            NodeState::Unvisited => {}
        }
        states[node] = NodeState::Visiting;

        for &next in graph[node].iter() {
            if !Self::dfs(next as usize, graph, states) {
                states[node] = NodeState::Unsafe;
                return false;
            }
        }

        states[node] = NodeState::Safe;
        return true;
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let graph = vec![
            vec![1, 2],
            vec![2, 3],
            vec![5],
            vec![0],
            vec![5],
            vec![],
            vec![],
        ];

        assert_eq!(Solution::eventual_safe_nodes(graph), vec![2, 4, 5, 6]);
    }

    #[test]
    fn case2() {
        let graph = vec![vec![0], vec![2, 3, 4], vec![3, 4], vec![0, 4], vec![]];
        assert_eq!(Solution::eventual_safe_nodes(graph), vec![4]);
    }
}
