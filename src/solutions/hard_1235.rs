struct Solution {}

impl Solution {
    pub fn job_scheduling(start_time: Vec<i32>, end_time: Vec<i32>, profit: Vec<i32>) -> i32 {
        let mut tasks = start_time
            .into_iter()
            .zip(end_time)
            .zip(profit)
            .map(|((start, end), profit)| (start, end, profit))
            .collect::<Vec<_>>();
        tasks.sort_by_key(|(start, _, _)| *start);

        let n = tasks.len();
        let mut next_task = vec![n; n];
        for (idx, (_start, end, _profit)) in tasks.iter().enumerate() {
            let next = tasks.partition_point(|(s, _, _)| s < end);
            next_task[idx] = next;
        }

        let mut dp = vec![0; n + 1];
        for i in (0..n).rev() {
            dp[i] = dp[i + 1].max(tasks[i].2 + dp[next_task[i]]);
        }

        dp[0]
    }
}

#[cfg(test)]
mod test {
    use super::*;

    // LeetCode 範例 1（也是教學頁的例子）：工作 0 + 工作 3 = 50 + 70
    #[test]
    fn case1() {
        assert_eq!(
            Solution::job_scheduling(vec![1, 2, 3, 3], vec![3, 4, 5, 6], vec![50, 10, 40, 70]),
            120
        );
    }

    // LeetCode 範例 2：[1,3] 20 + [4,6] 70 + [6,9] 60
    #[test]
    fn case2() {
        assert_eq!(
            Solution::job_scheduling(
                vec![1, 2, 3, 4, 6],
                vec![3, 5, 10, 6, 9],
                vec![20, 20, 100, 70, 60]
            ),
            150
        );
    }

    // LeetCode 範例 3：三個工作都從 1 開始，只能選一個
    #[test]
    fn case3() {
        assert_eq!(
            Solution::job_scheduling(vec![1, 1, 1], vec![2, 3, 4], vec![5, 6, 4]),
            6
        );
    }

    // end == 下一個 start 可以接上（用 > 會錯成 50）
    #[test]
    fn touching_end_and_start() {
        assert_eq!(
            Solution::job_scheduling(vec![1, 3], vec![3, 5], vec![50, 40]),
            90
        );
    }

    // 輸入沒照 start 排好：要先排序才對
    #[test]
    fn unsorted_input() {
        assert_eq!(
            Solution::job_scheduling(vec![3, 1], vec![5, 3], vec![40, 50]),
            90
        );
    }

    // 真的重疊：只能選比較大的那個
    #[test]
    fn overlapping_pick_larger() {
        assert_eq!(
            Solution::job_scheduling(vec![1, 2], vec![3, 4], vec![5, 6]),
            6
        );
    }

    // 只有一個工作
    #[test]
    fn single_job() {
        assert_eq!(Solution::job_scheduling(vec![1], vec![2], vec![7]), 7);
    }
}
