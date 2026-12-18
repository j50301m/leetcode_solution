use std::collections::VecDeque;

struct Solution {}
impl Solution {
    pub fn shortest_bridge(mut grid: Vec<Vec<i32>>) -> i32 {
        let mut queue = Self::dfs(&mut grid);
        Self::bfs(&mut grid, &mut queue)
    }

    fn dfs(grid: &mut Vec<Vec<i32>>) -> VecDeque<(usize, usize, i32)> {
        let n = grid.len();
        let mut start = (0, 0);
        'outer: for i in 0..n {
            for j in 0..n {
                if grid[i][j] == 1 {
                    start = (i, j);
                    break 'outer;
                }
            }
        }

        let mut stack = vec![start];
        let mut result = VecDeque::new();
        grid[start.0][start.1] = 2;
        while let Some((row, col)) = stack.pop() {
            result.push_front((row, col, 0));

            for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let r = row as i32 + dr;
                let c = col as i32 + dc;
                if r < 0 || r > n as i32 - 1 || c < 0 || c > n as i32 - 1 {
                    continue;
                }

                let (r, c) = (r as usize, c as usize);
                if grid[r][c] == 2 || grid[r][c] == 0 {
                    continue;
                }
                grid[r][c] = 2;
                stack.push((r, c));
            }
        }

        result
    }

    fn bfs(grid: &mut Vec<Vec<i32>>, queue: &mut VecDeque<(usize, usize, i32)>) -> i32 {
        let n = grid.len();
        while let Some((row, col, cost)) = queue.pop_back() {
            for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let r = row as i32 + dr;
                let c = col as i32 + dc;
                if r < 0 || r > n as i32 - 1 || c < 0 || c > n as i32 - 1 {
                    continue;
                }

                let (r, c) = (r as usize, c as usize);
                match grid[r][c] {
                    0 => {
                        grid[r][c] = 2;
                        queue.push_front((r, c, cost + 1));
                    }
                    1 => {
                        return cost;
                    }
                    _ => {}
                }
            }
        }

        0
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let grid: Vec<Vec<i32>> = vec![vec![0, 1], vec![1, 0]];
        assert_eq!(Solution::shortest_bridge(grid), 1);
    }

    #[test]
    fn case2() {
        let grid: Vec<Vec<i32>> = vec![vec![0, 1, 0], vec![0, 0, 0], vec![0, 0, 1]];
        assert_eq!(Solution::shortest_bridge(grid), 2);
    }

    #[test]
    fn case3() {
        let grid: Vec<Vec<i32>> = vec![
            vec![1, 1, 1, 1, 1],
            vec![1, 0, 0, 0, 1],
            vec![1, 0, 1, 0, 1],
            vec![1, 0, 0, 0, 1],
            vec![1, 1, 1, 1, 1],
        ];
        assert_eq!(Solution::shortest_bridge(grid), 1);
    }
}
