struct Solution {}

impl Solution {
    pub fn super_egg_drop(k: i32, n: i32) -> i32 {
        let n = n as usize;
        let k = k as usize;
        let mut dp = vec![vec![0; n + 1]; k + 1];

        for floors in 1..=n {
            dp[0][floors] = n + 1;
        }

        for eggs in 1..=k {
            for floors in 1..=n {
                // 隨著 drop_floor 變大：
                //   破了 = dp[eggs - 1][drop_floor - 1]  只會變大或不變
                //   沒破 = dp[eggs][floors - drop_floor] 只會變小或不變
                // 二分搜找「第一個 破了 >= 沒破」的 drop_floor，就是交叉點
                let mut left = 1;
                let mut right = floors;
                while left < right {
                    let mid = left + (right - left) / 2;
                    let broken_cost = dp[eggs - 1][mid - 1];
                    let intact_cost = dp[eggs][floors - mid];
                    if broken_cost < intact_cost {
                        left = mid + 1;
                    } else {
                        right = mid;
                    }
                }

                let cost_at = |drop_floor: usize| {
                    1 + dp[eggs - 1][drop_floor - 1].max(dp[eggs][floors - drop_floor])
                };

                let mut best = cost_at(left);
                if left > 1 {
                    best = best.min(cost_at(left - 1));
                }
                dp[eggs][floors] = best;
            }
        }

        dp[k][n] as i32
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(Solution::super_egg_drop(1, 2), 2);
    }
    #[test]
    fn case2() {
        assert_eq!(Solution::super_egg_drop(2, 6), 3);
    }

    #[test]
    fn case3() {
        assert_eq!(Solution::super_egg_drop(3, 14), 4);
    }

    // 1 顆蛋只能一層一層丟：原本的 i / 2 + 1 會得到 2
    #[test]
    fn one_egg_three_floors() {
        assert_eq!(Solution::super_egg_drop(1, 3), 3);
    }

    // 原本 2^i 跳的公式會得到 26
    #[test]
    fn two_eggs_hundred_floors() {
        assert_eq!(Solution::super_egg_drop(2, 100), 14);
    }

    // 只有 1 層：丟 1 次就知道
    #[test]
    fn one_floor() {
        assert_eq!(Solution::super_egg_drop(2, 1), 1);
    }

    // 最大輸入：蛋夠多時就是對半切，2^14 - 1 = 16383 >= 10000
    #[test]
    fn max_input() {
        assert_eq!(Solution::super_egg_drop(100, 10000), 14);
    }
}
