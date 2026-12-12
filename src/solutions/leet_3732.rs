struct Solution {}

impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let mut first = 0i64;
        let mut second = 0i64;
        for num in nums {
            let num = num.abs() as i64;
            if num > second {
                second = num;
            }
            if second > first {
                std::mem::swap(&mut first, &mut second);
            }
        }

        first * second * 100000
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let nums: Vec<i32> = vec![-5, 7, 0];
        assert_eq!(Solution::max_product(nums), 3500000);
    }
}
