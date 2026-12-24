struct Solution {}

impl Solution {
    pub fn bulb_switch(n: i32) -> i32 {
        n.isqrt()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(Solution::bulb_switch(9), 3);
    }
}
