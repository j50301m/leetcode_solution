use std::collections::VecDeque;

struct Solution {}

impl Solution {
    pub fn shortest_path_binary_matrix(grid: Vec<Vec<i32>>) -> i32 {
        let n = grid.len();

        let mut visited = vec![vec![1000; n]; n];
        let mut queue = VecDeque::new();
        if grid[0][0] == 0 {
            queue.push_front((0, 0));
            visited[0][0] = 1;
        }

        while let Some((row, col)) = queue.pop_back() {
            if row == n - 1 && col == n - 1 {
                return visited[row][col];
            }

            let cost = visited[row][col];
            for (dr, dc) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (-1, 1),
                (1, -1),
                (-1, -1),
            ] {
                let r = row as i32 + dr;
                let c = col as i32 + dc;

                if r < 0 || r > n as i32 - 1 || c < 0 || c > n as i32 - 1 {
                    continue;
                }

                let (r, c) = (r as usize, c as usize);
                if grid[r][c] == 1 {
                    continue;
                }

                if visited[r][c] <= cost + 1 {
                    continue;
                }

                visited[r][c] = cost + 1;
                queue.push_front((r, c));
            }
        }

        -1
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let grid: Vec<Vec<i32>> = vec![vec![0, 1], vec![1, 0]];
        assert_eq!(Solution::shortest_path_binary_matrix(grid), 2);
    }

    #[test]
    fn case2() {
        let grid: Vec<Vec<i32>> = vec![vec![0, 0, 0], vec![1, 1, 0], vec![1, 1, 0]];
        assert_eq!(Solution::shortest_path_binary_matrix(grid), 4);
    }

    #[test]
    fn case3() {
        let grid: Vec<Vec<i32>> = vec![vec![1, 0, 0], vec![1, 1, 0], vec![1, 1, 0]];
        assert_eq!(Solution::shortest_path_binary_matrix(grid), -1);
    }
}
