use std::collections::VecDeque;

struct Solution {}

impl Solution {
    pub fn num_of_minutes(n: i32, head_id: i32, manager: Vec<i32>, inform_time: Vec<i32>) -> i32 {
        let n = n as usize;
        let mut subordinates = vec![Vec::new(); n];
        for (idx, &m) in manager.iter().enumerate() {
            if m == -1 {
                continue;
            }
            subordinates[m as usize].push(idx);
        }

        let mut queue = VecDeque::new();
        let mut max_spent = 0;
        queue.push_front((head_id as usize, 0));
        while let Some((m, spent)) = queue.pop_back() {
            max_spent = max_spent.max(spent);
            if subordinates[m].is_empty() {
                continue;
            }

            for &s in subordinates[m].iter() {
                queue.push_front((s, spent + inform_time[m]));
            }
        }

        max_spent
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let n: i32 = 1;
        let head_id: i32 = 0;
        let manager: Vec<i32> = vec![-1];
        let inform_time: Vec<i32> = vec![0];
        assert_eq!(
            Solution::num_of_minutes(n, head_id, manager, inform_time),
            0
        );
    }

    #[test]
    fn case2() {
        let n: i32 = 6;
        let head_id: i32 = 2;
        let manager: Vec<i32> = vec![2, 2, -1, 2, 2, 2];
        let inform_time: Vec<i32> = vec![0, 0, 1, 0, 0, 0];
        assert_eq!(
            Solution::num_of_minutes(n, head_id, manager, inform_time),
            1
        );
    }
}
