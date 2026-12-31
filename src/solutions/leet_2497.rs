use std::cmp::Reverse;

struct Solution {}

impl Solution {
    pub fn max_star_sum(vals: Vec<i32>, edges: Vec<Vec<i32>>, k: i32) -> i32 {
        let (n, k) = (vals.len(), k as usize);
        let mut graph = vec![Vec::new(); n];
        for edge in edges {
            let (n1, n2) = (edge[0] as usize, edge[1] as usize);
            graph[n1].push(n2);
            graph[n2].push(n1);
        }

        let mut ans = i32::MIN;
        for (i, neighbors) in graph.iter_mut().enumerate() {
            neighbors.sort_by_key(|&j| Reverse(vals[j]));

            let extra: i32 = neighbors
                .iter()
                .map(|&j| vals[j])
                .take_while(|&v| v > 0)
                .take(k)
                .sum();

            ans = ans.max(vals[i] + extra);
        }
        ans
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let vals: Vec<i32> = vec![1, 2, 3, 4, 10, -10, -20];
        let edges: Vec<Vec<i32>> = vec![
            vec![0, 1],
            vec![1, 2],
            vec![1, 3],
            vec![3, 4],
            vec![3, 5],
            vec![3, 6],
        ];
        let k: i32 = 2;
        assert_eq!(Solution::max_star_sum(vals, edges, k), 16);
    }

    #[test]
    fn case2() {
        let vals: Vec<i32> = vec![-5];
        let edges: Vec<Vec<i32>> = vec![];
        let k: i32 = 0;
        assert_eq!(Solution::max_star_sum(vals, edges, k), -5);
    }
}
