struct Solution {}

impl Solution {
    pub fn num_islands(mut grid: Vec<Vec<char>>) -> i32 {
        let (m, n) = (grid.len(), grid[0].len());

        let mut count = 0;
        for i in 0..m {
            for j in 0..n {
                if grid[i][j] == '0' {
                    continue;
                }

                Self::dfs(i, j, &mut grid);
                count += 1;
            }
        }

        count
    }

    fn dfs(row: usize, col: usize, grid: &mut Vec<Vec<char>>) {
        if grid[row][col] == '0' {
            return;
        }

        let (m, n) = (grid.len(), grid[0].len());
        grid[row][col] = '0';

        for (dr, dc) in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
            let r = row as i32 + dr;
            let c = col as i32 + dc;

            if r < 0 || r > m as i32 - 1 || c < 0 || c > n as i32 - 1 {
                continue;
            }
            Self::dfs(r as usize, c as usize, grid);
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let grid: Vec<Vec<char>> = vec![
            vec!['1', '1', '1', '1', '0'],
            vec!['1', '1', '0', '1', '0'],
            vec!['1', '1', '0', '0', '0'],
            vec!['0', '0', '0', '0', '0'],
        ];

        assert_eq!(Solution::num_islands(grid), 1);
    }

    #[test]
    fn case2() {
        let grid: Vec<Vec<char>> = vec![
            vec!['1', '1', '0', '0', '0'],
            vec!['1', '1', '0', '0', '0'],
            vec!['0', '0', '1', '0', '0'],
            vec!['0', '0', '0', '1', '1'],
        ];

        assert_eq!(Solution::num_islands(grid), 3);
    }
}
