use std::collections::VecDeque;

struct Solution {}

impl Solution {
    pub fn max_distance(grid: Vec<Vec<i32>>) -> i32 {
        let n = grid.len();

        let mut queue = VecDeque::new();
        for i in 0..n {
            for j in 0..n {
                if grid[i][j] == 0 {
                    continue;
                }
                queue.push_front((i, j, 0));
            }
        }

        let mut visited: Vec<Vec<i32>> = vec![vec![i32::MAX; n]; n];
        let mut max_cost = 0;
        while let Some((row, col, cost)) = queue.pop_back() {
            if visited[row][col] <= cost {
                continue;
            }
            visited[row][col] = cost;
            max_cost = max_cost.max(cost);

            for (dr, dc) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let r = row as i32 + dr;
                let c = col as i32 + dc;

                if r < 0 || r > n as i32 - 1 || c < 0 || c > n as i32 - 1 {
                    continue;
                }

                if visited[r as usize][c as usize] > cost + 1 {
                    queue.push_front((r as usize, c as usize, cost + 1));
                }
            }
        }

        if max_cost == 0 {
            return -1;
        }
        max_cost
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let grid: Vec<Vec<i32>> = vec![vec![1, 0, 1], vec![0, 0, 0], vec![1, 0, 1]];
        assert_eq!(Solution::max_distance(grid), 2);
    }

    #[test]
    fn case2() {
        let grid: Vec<Vec<i32>> = vec![vec![1, 0, 0], vec![0, 0, 0], vec![0, 0, 0]];
        assert_eq!(Solution::max_distance(grid), 4);
    }
}
