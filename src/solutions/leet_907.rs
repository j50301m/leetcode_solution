struct Solution {}

impl Solution {
    pub fn sum_subarray_mins(arr: Vec<i32>) -> i32 {
        let n = arr.len();
        let mut stack = Vec::new();
        let mut total = 0;
        const MOD: i64 = 1000000007;
        for r in 0..=n {
            while let Some(&i) = stack.last() {
                if r < n && arr[r] >= arr[i] {
                    break;
                }

                stack.pop();
                let left = stack.last().map_or(i + 1, |&l| i - l) as i64;
                let right = (r - i) as i64;
                total = (total + left * right * arr[i] as i64) % MOD;
            }

            if r < n {
                stack.push(r);
            }
        }

        total as i32
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let arr: Vec<i32> = vec![3, 1, 2, 4];
        assert_eq!(Solution::sum_subarray_mins(arr), 17);
    }
}
