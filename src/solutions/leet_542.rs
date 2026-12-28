use std::collections::VecDeque;

struct Solution {}

impl Solution {
    pub fn update_matrix(mat: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let m = mat.len();
        let n = mat[0].len();
        let mut queue = VecDeque::new(); // (row,col,cost)
        for i in 0..m {
            for j in 0..n {
                if mat[i][j] == 0 {
                    queue.push_front((i, j, 0));
                }
            }
        }

        let mut ans = vec![vec![i32::MAX; n]; m];
        while let Some((row, col, cost)) = queue.pop_back() {
            if ans[row][col] <= cost {
                continue;
            }

            ans[row][col] = cost;
            for (dr, dc) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let r = row as i32 + dr;
                let c = col as i32 + dc;

                if r < 0 || r > m as i32 - 1 || c < 0 || c > n as i32 - 1 {
                    continue;
                }

                if ans[r as usize][c as usize] > cost + 1 {
                    queue.push_front((r as usize, c as usize, cost + 1));
                }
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
        let mat: Vec<Vec<i32>> = vec![vec![0, 0, 0], vec![0, 1, 0], vec![0, 0, 0]];
        assert_eq!(Solution::update_matrix(mat.clone()), mat);
    }
}
