struct Solution {}

impl Solution {
    pub fn friend_requests(
        n: i32,
        restrictions: Vec<Vec<i32>>,
        requests: Vec<Vec<i32>>,
    ) -> Vec<bool> {
        let n = n as usize;

        let mut parents = (0..n).collect::<Vec<usize>>();
        let mut ans = vec![false; requests.len()];
        for (i, request) in requests.iter().enumerate() {
            let root_a = Self::find(&mut parents, request[0] as usize);
            let root_b = Self::find(&mut parents, request[1] as usize);
            if root_a == root_b {
                ans[i] = true;
                continue;
            }

            let conflict = restrictions.iter().any(|r| {
                let root_x = Self::find(&mut parents, r[0] as usize);
                let root_y = Self::find(&mut parents, r[1] as usize);
                (root_x == root_a && root_y == root_b) || (root_y == root_a && root_x == root_b)
            });
            if conflict {
                continue;
            }

            parents[root_b] = root_a;
            ans[i] = true;
        }

        ans
    }

    fn find(parents: &mut [usize], a: usize) -> usize {
        let x = parents[a];
        if x != a {
            let root = Self::find(parents, x);
            parents[a] = root;
        };
        parents[a]
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(
            Solution::friend_requests(3, vec![vec![0, 1]], vec![vec![0, 2], vec![2, 1]]),
            vec![true, false]
        );
    }

    #[test]
    fn case2() {
        assert_eq!(
            Solution::friend_requests(3, vec![vec![0, 1]], vec![vec![1, 2], vec![0, 2]]),
            vec![true, false]
        );
    }

    #[test]
    fn case3() {
        assert_eq!(
            Solution::friend_requests(
                5,
                vec![vec![0, 1], vec![1, 2], vec![2, 3]],
                vec![vec![0, 4], vec![1, 2], vec![3, 1], vec![3, 4]]
            ),
            vec![true, false, true, false]
        );
    }

    // 跟 case1 一樣，只是 restriction 寫成 [1, 0]（反方向）
    #[test]
    fn reversed_restriction() {
        assert_eq!(
            Solution::friend_requests(3, vec![vec![1, 0]], vec![vec![0, 2], vec![2, 1]]),
            vec![true, false]
        );
    }
}
