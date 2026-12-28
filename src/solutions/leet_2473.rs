use std::{cmp::Reverse, collections::BinaryHeap};

struct Solution {}

impl Solution {
    pub fn min_cost(n: i32, roads: Vec<Vec<i32>>, apple_cost: Vec<i32>, k: i32) -> Vec<i64> {
        let k = k as i64;
        let mut graph = vec![Vec::new(); n as usize];
        for road in roads.iter() {
            let (a, b, cost) = (road[0] as usize - 1, road[1] as usize - 1, road[2] as i64);
            graph[a].push((b, cost));
            graph[b].push((a, cost));
        }

        let mut heap = BinaryHeap::new();
        for (idx, &cost) in apple_cost.iter().enumerate() {
            heap.push(Reverse((cost as i64, idx)));
        }

        let mut ans = vec![i64::MAX; apple_cost.len()];
        while let Some(Reverse((cost, node))) = heap.pop() {
            if ans[node] <= cost {
                continue;
            }

            ans[node] = cost;
            for &(next, fare) in graph[node].iter() {
                let next_cost = cost + fare * (k + 1);
                if next_cost >= ans[next] {
                    continue;
                }
                heap.push(Reverse((next_cost, next)));
            }
        }

        ans
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let n: i32 = 4;
        let roads: Vec<Vec<i32>> = vec![
            vec![1, 2, 4],
            vec![2, 3, 2],
            vec![2, 4, 5],
            vec![3, 4, 1],
            vec![1, 3, 4],
        ];
        let apple_cost: Vec<i32> = vec![56, 42, 102, 301];
        let k: i32 = 2;

        assert_eq!(
            Solution::min_cost(n, roads, apple_cost, k),
            vec![54, 42, 48, 51]
        );
    }
}
