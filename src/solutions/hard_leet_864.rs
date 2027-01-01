use std::collections::{HashMap, VecDeque};

struct Solution {}

impl Solution {
    pub fn shortest_path_all_keys(grid: Vec<String>) -> i32 {
        let (m, n, grid, map, start) = Self::build_map(&grid);
        let size = 2_usize.pow(map.len() as u32);
        let mut visited = vec![vec![vec![i32::MAX; size]; n]; m];

        let mut queue = VecDeque::from([(start, 0, 0)]);
        visited[start.0][start.1][0] = 0;
        while let Some(((row, col), mask, cost)) = queue.pop_back() {
            if mask == size - 1 {
                return cost;
            }

            for (dr, dc) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let r = row as i32 + dr;
                let c = col as i32 + dc;

                if r < 0 || r > m as i32 - 1 || c < 0 || c > n as i32 - 1 {
                    continue;
                }

                let (r, c) = (r as usize, c as usize);
                let b = grid[r][c];
                if b == b'#' {
                    continue;
                }

                if b.is_ascii_uppercase() && !Self::unlock(b, &map, mask) {
                    continue;
                }

                let next_mask = if b.is_ascii_lowercase() {
                    let idx = map.get(&b).unwrap();
                    mask | 1 << idx
                } else {
                    mask
                };

                if visited[r][c][next_mask] <= cost + 1 {
                    continue;
                }

                visited[r][c][next_mask] = cost + 1;
                queue.push_front(((r, c), next_mask, cost + 1));
            }
        }

        -1
    }

    fn unlock(lock: u8, map: &HashMap<u8, usize>, mask: usize) -> bool {
        let key = lock.to_ascii_lowercase();
        let idx = map.get(&key).unwrap();

        if (mask >> idx) & 1 == 1 {
            return true;
        }

        false
    }

    fn build_map(
        grid: &Vec<String>,
    ) -> (
        usize,
        usize,
        Vec<Vec<u8>>,
        HashMap<u8, usize>,
        (usize, usize),
    ) {
        let (m, n) = (grid.len(), grid[0].len());
        let mut idx = 0;
        let mut map = HashMap::new();
        let mut start = (0, 0);
        let mut new_grid = vec![vec![0u8; n]; m];
        for (i, s) in grid.iter().enumerate() {
            let bytes = s.as_bytes();
            for (j, &b) in bytes.iter().enumerate() {
                if b.is_ascii_lowercase() {
                    map.insert(b, idx);
                    idx += 1;
                }
                if b == b'@' {
                    start = (i, j);
                }
                new_grid[i][j] = b;
            }
        }

        (m, n, new_grid, map, start)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let grid: Vec<String> = vec![
            "@.a..".to_string(),
            "###.#".to_string(),
            "b.A.B".to_string(),
        ];

        assert_eq!(Solution::shortest_path_all_keys(grid), 8);
    }
}
