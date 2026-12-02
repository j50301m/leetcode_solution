use std::{cmp::Reverse, collections::BinaryHeap};

struct Solution {}

impl Solution {
    pub fn minimum_effort_path(heights: Vec<Vec<i32>>) -> i32 {
        let n = heights.len();
        let m = heights[0].len();
        let n_i32 = n as i32;
        let m_i32 = m as i32;
        let mut heap = BinaryHeap::new();
        let mut visited = vec![vec![i32::MAX; m]; n];
        visited[0][0] = 0;
        heap.push(Reverse((0, 0i32, 0i32))); // steep, curr_node
        while let Some(Reverse((steep, row, col))) = heap.pop() {
            if visited[row as usize][col as usize] < steep {
                continue;
            }

            if row == n_i32 - 1 && col == m_i32 - 1 {
                return steep;
            }

            for (dr, dc) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let r = row + dr;
                let c = col + dc;

                if r < 0 || r >= n_i32 || c < 0 || c >= m_i32 {
                    continue;
                }

                let (r, c) = (r as usize, c as usize);
                let diff = (heights[r][c] - heights[row as usize][col as usize])
                    .abs()
                    .max(steep);

                if visited[r][c] > diff {
                    visited[r][c] = diff;
                    heap.push(Reverse((diff, r as i32, c as i32)));
                }
            }
        }

        unreachable!()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(
            Solution::minimum_effort_path(vec![vec![1, 2, 2], vec![3, 8, 2], vec![5, 3, 5]]),
            2
        );
    }

    #[test]
    fn case2() {
        assert_eq!(
            Solution::minimum_effort_path(vec![vec![1, 10, 6, 7, 9, 10, 4, 9]]),
            9
        );
    }
}
