struct Solution {}

impl Solution {
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
        let n = n as usize;
        let mut pre = vec![0; n];
        for edge in edges.iter() {
            let (from, to) = (edge[0] as usize, edge[1] as usize);
            pre[to] |= 1 << from;
        }

        let size: usize = 1 << n;
        let mut dp = vec![-1; size];
        dp[0] = 0;
        for mask in 0..size {
            if dp[mask] == -1 {
                continue;
            }

            let pos = mask.count_ones() as i32 + 1;
            for i in 0..n {
                let bit = 1 << i;
                if (mask & bit) != 0 {
                    continue;
                }

                if (mask & pre[i]) != pre[i] {
                    continue;
                }

                let gain = score[i] * pos;
                let next = mask | bit;
                dp[next] = dp[next].max(gain + dp[mask]);
            }
        }

        dp[size - 1]
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let n: i32 = 2;
        let edges: Vec<Vec<i32>> = vec![vec![0, 1]];
        let score: Vec<i32> = vec![2, 3];
        assert_eq!(Solution::max_profit(n, edges, score), 8);
    }

    #[test]
    fn requires_all_parents() {
        let edges = vec![vec![1, 2], vec![0, 2]];
        assert_eq!(Solution::max_profit(3, edges, vec![1, 2, 1]), 8);
    }

    #[test]
    fn submitted_case() {
        let edges = vec![vec![2, 3], vec![1, 2], vec![1, 3], vec![0, 3]];
        let score = vec![48924, 14247, 47685, 37414];
        assert_eq!(Solution::max_profit(4, edges, score), 406045);
    }
}
