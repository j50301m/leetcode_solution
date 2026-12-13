struct Solution {}

impl Solution {
    pub fn critical_connections(n: i32, connections: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let n = n as usize;
        let mut graph = vec![Vec::new(); n];
        for conn in connections.iter() {
            let (u, v) = (conn[0] as usize, conn[1] as usize);
            graph[u].push(v);
            graph[v].push(u);
        }

        let mut bridges = Vec::new();
        let mut stack = vec![(0, 0)];
        let mut disc = vec![i32::MAX; n];
        let mut low = vec![i32::MAX; n];
        let mut time = 1;
        disc[0] = 0;
        low[0] = 0;

        while let Some(&(node, from)) = stack.last() {
            if graph[node].is_empty() {
                low[from] = low[from].min(low[node]);

                if low[node] > disc[from] {
                    bridges.push(vec![from as i32, node as i32]);
                }
                stack.pop();
                continue;
            }

            while let Some(next) = graph[node].pop() {
                if next == from {
                    continue;
                }
                if disc[next] == i32::MAX {
                    disc[next] = time;
                    low[next] = time;
                    time += 1;
                    stack.push((next, node));
                    break;
                } else {
                    low[node] = low[node].min(disc[next]);
                }
            }
        }

        bridges
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn assert_bridges(n: i32, connections: Vec<Vec<i32>>, expected: Vec<Vec<i32>>) {
        let mut actual = Solution::critical_connections(n, connections);
        for edge in &mut actual {
            edge.sort_unstable();
        }
        actual.sort_unstable();
        assert_eq!(actual, expected);
    }

    #[test]
    fn cycle_with_leaf_has_one_bridge() {
        assert_bridges(
            4,
            vec![vec![0, 1], vec![1, 2], vec![2, 0], vec![1, 3]],
            vec![vec![1, 3]],
        );
    }

    #[test]
    fn single_connection_is_a_bridge() {
        assert_bridges(2, vec![vec![0, 1]], vec![vec![0, 1]]);
    }

    #[test]
    fn cycle_has_no_bridges() {
        assert_bridges(
            4,
            vec![vec![0, 1], vec![1, 2], vec![2, 3], vec![3, 0]],
            vec![],
        );
    }

    #[test]
    fn every_connection_in_a_chain_is_a_bridge() {
        assert_bridges(
            4,
            vec![vec![0, 1], vec![1, 2], vec![2, 3]],
            vec![vec![0, 1], vec![1, 2], vec![2, 3]],
        );
    }

    #[test]
    fn only_the_connection_between_cycles_is_a_bridge() {
        assert_bridges(
            6,
            vec![
                vec![0, 1],
                vec![1, 2],
                vec![2, 0],
                vec![1, 3],
                vec![3, 4],
                vec![4, 5],
                vec![5, 3],
            ],
            vec![vec![1, 3]],
        );
    }
}
