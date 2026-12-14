struct Solution {}

impl Solution {
    pub fn count_pyramids(grid: Vec<Vec<i32>>) -> i32 {
        let m = grid.len();
        let n = grid[0].len();
        let mut dp = vec![vec![0; n]; m];
        let mut count = 0;
        for r in (0..m).rev() {
            for c in 0..n {
                if grid[r][c] == 0 {
                    continue;
                }

                let mut height = 1;
                if r + 1 < m && c > 0 && c + 1 < n {
                    height += dp[r + 1][c - 1].min(dp[r + 1][c]).min(dp[r + 1][c + 1]);
                }
                dp[r][c] = height;
                count += dp[r][c] - 1;
            }
        }

        dp = vec![vec![0; n]; m];
        for r in 0..m {
            for c in 0..n {
                if grid[r][c] == 0 {
                    continue;
                }

                let mut height = 1;
                if r > 0 && c > 0 && c + 1 < n {
                    height += dp[r - 1][c - 1].min(dp[r - 1][c]).min(dp[r - 1][c + 1]);
                }
                dp[r][c] = height;
                count += dp[r][c] - 1;
            }
        }

        count
    }
}

#[cfg(test)]
mod test {
    use super::Solution;

    #[test]
    fn counts_one_downward_pyramid() {
        let grid = vec![vec![0, 1, 0], vec![1, 1, 1]];
        assert_eq!(Solution::count_pyramids(grid), 1);
    }

    #[test]
    fn counts_one_upward_pyramid() {
        let grid = vec![vec![1, 1, 1], vec![0, 1, 0]];
        assert_eq!(Solution::count_pyramids(grid), 1);
    }

    #[test]
    fn counts_multiple_heights_and_both_directions() {
        let grid = vec![
            vec![0, 0, 1, 0, 0],
            vec![0, 1, 1, 1, 0],
            vec![1, 1, 1, 1, 1],
        ];
        // Five pyramids expand downward, including one of height 3. One expands upward.
        assert_eq!(Solution::count_pyramids(grid), 6);
    }

    #[test]
    fn counts_zero_when_all_cells_are_zero() {
        let grid = vec![vec![0, 0, 0], vec![0, 0, 0]];
        assert_eq!(Solution::count_pyramids(grid), 0);
    }

    #[test]
    fn rejects_apex_on_column_boundary() {
        let grid = vec![vec![1, 0, 0], vec![1, 1, 0], vec![0, 0, 0]];
        assert_eq!(Solution::count_pyramids(grid), 0);
    }

    #[test]
    fn rejects_pyramid_with_missing_base_center() {
        let grid = vec![vec![0, 1, 0], vec![1, 0, 1]];
        assert_eq!(Solution::count_pyramids(grid), 0);
    }
}
