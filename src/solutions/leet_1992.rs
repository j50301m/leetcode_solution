struct Solution {}

impl Solution {
    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let (m, n) = (land.len(), land[0].len());
        let mut ans = Vec::new();
        let mut visited = vec![vec![false; n]; m];
        for row in 0..m {
            for col in 0..n {
                if land[row][col] == 0 || visited[row][col] {
                    continue;
                }

                let (end_r, end_c) = Self::dfs(row as i32, col as i32, &land, &mut visited);
                ans.push(vec![row as i32, col as i32, end_r, end_c]);
            }
        }

        ans
    }

    fn dfs(row: i32, col: i32, land: &[Vec<i32>], visited: &mut [Vec<bool>]) -> (i32, i32) {
        visited[row as usize][col as usize] = true;

        let (mut far_x, mut far_y) = (row, col);
        for (dr, dc) in [(1, 0), (0, 1)] {
            let r = row + dr;
            let c = col + dc;

            if r < 0 || r >= land.len() as i32 || c < 0 || c >= land[0].len() as i32 {
                continue;
            }

            if land[r as usize][c as usize] == 0 || visited[r as usize][c as usize] {
                continue;
            }

            visited[r as usize][c as usize] = true;
            let candidate = Self::dfs(r, c, land, visited);
            if candidate.0 + candidate.1 > far_x + far_y {
                far_x = candidate.0;
                far_y = candidate.1;
            }
        }

        (far_x, far_y)
    }
}

#[cfg(test)]
mod test {
    use super::Solution;

    #[test]
    fn returns_no_groups_for_all_forest() {
        let land = vec![vec![0, 0], vec![0, 0]];
        assert!(Solution::find_farmland(land).is_empty());
    }

    #[test]
    fn finds_single_cell_surrounded_by_forest() {
        let land = vec![vec![0, 0, 0], vec![0, 1, 0], vec![0, 0, 0]];
        assert_eq!(Solution::find_farmland(land), vec![vec![1, 1, 1, 1]]);
    }

    #[test]
    fn finds_one_horizontal_group() {
        let land = vec![vec![0, 1, 1, 1, 0]];
        assert_eq!(Solution::find_farmland(land), vec![vec![0, 1, 0, 3]]);
    }

    #[test]
    fn finds_one_vertical_group() {
        let land = vec![vec![0, 1, 0], vec![0, 1, 0], vec![0, 1, 0]];
        assert_eq!(Solution::find_farmland(land), vec![vec![0, 1, 2, 1]]);
    }

    #[test]
    fn keeps_diagonally_touching_groups_separate() {
        let land = vec![vec![1, 0, 0], vec![0, 1, 1], vec![0, 1, 1]];
        let mut groups = Solution::find_farmland(land);
        groups.sort_unstable();
        assert_eq!(groups, vec![vec![0, 0, 0, 0], vec![1, 1, 2, 2]]);
    }

    #[test]
    fn finds_rectangle_covering_entire_grid() {
        let land = vec![vec![1, 1, 1], vec![1, 1, 1]];
        assert_eq!(Solution::find_farmland(land), vec![vec![0, 0, 1, 2]]);
    }
}
