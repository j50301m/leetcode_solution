use std::collections::VecDeque;

struct Solution {}

impl Solution {
    pub fn highest_peak(is_water: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let (m, n) = (is_water.len(), is_water[0].len());
        let mut queue = VecDeque::new();
        for i in 0..m {
            for j in 0..n {
                if is_water[i][j] == 1 {
                    queue.push_front((i, j, 0));
                }
            }
        }

        let mut grid = vec![vec![i32::MAX; n]; m];
        while let Some((row, col, height)) = queue.pop_back() {
            if grid[row][col] <= height {
                continue;
            }

            grid[row][col] = height;
            for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let r = row as i32 + dr;
                let c = col as i32 + dc;

                if r < 0 || r > m as i32 - 1 || c < 0 || c > n as i32 - 1 {
                    continue;
                }

                queue.push_front((r as usize, c as usize, height + 1));
            }
        }

        grid
    }
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn case1() {
        let is_water: Vec<Vec<i32>> = vec![vec![0, 1], vec![0, 0]];
        assert_eq!(
            Solution::highest_peak(is_water),
            vec![vec![1, 0], vec![2, 1]]
        );
    }
}
