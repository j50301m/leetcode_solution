struct Solution {}

impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();
        let mut lit = vec![false; n];
        for (idx, &coverage) in lights.iter().enumerate() {
            if coverage == 0 {
                continue;
            }
            let start = (idx as i32 - coverage).max(0) as usize;
            let end = (idx + coverage as usize).min(n - 1);
            for i in start..=end {
                lit[i] = true;
            }
        }

        let mut count = 0;
        for idx in 0..n {
            if lit[idx] == true {
                continue;
            }

            let pos = (idx + 1).min(n - 1);
            let start = (pos as i32 - 1).max(0) as usize;
            let end = (pos + 1).min(n - 1);
            for i in start..=end {
                lit[i] = true;
            }
            count += 1;
        }

        count
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let lights: Vec<i32> = vec![0, 0, 0, 0];
        assert_eq!(Solution::min_lights(lights), 2);
    }
}
