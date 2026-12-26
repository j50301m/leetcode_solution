use std::collections::VecDeque;

struct Solution {}

impl Solution {
    pub fn can_reach(arr: Vec<i32>, start: i32) -> bool {
        let start = start as usize;

        let mut visited = vec![false; arr.len()];
        visited[start] = true;
        let mut queue = VecDeque::from([start]);

        while let Some(node) = queue.pop_back() {
            let step = arr[node] as usize;
            if step == 0 {
                return true;
            }

            if node + step < arr.len() && !visited[node + step] {
                visited[node + step] = true;
                queue.push_front(node + step);
            }

            if node >= step && !visited[node - step] {
                visited[node - step] = true;
                queue.push_front(node - step);
            }
        }

        false
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let arr: Vec<i32> = vec![4, 2, 3, 0, 3, 1, 2];
        let start: i32 = 5;
        assert_eq!(Solution::can_reach(arr, start), true);
    }

    #[test]
    fn case2() {
        let arr: Vec<i32> = vec![4, 2, 3, 0, 3, 1, 2];
        let start: i32 = 0;
        assert_eq!(Solution::can_reach(arr, start), true);
    }

    #[test]
    fn case3() {
        let arr: Vec<i32> = vec![3, 0, 2, 1, 2];
        let start: i32 = 2;
        assert_eq!(Solution::can_reach(arr, start), false);
    }
}
