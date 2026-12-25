use std::collections::HashSet;

struct Solution {}

impl Solution {
    pub fn flip_lights(n: i32, presses: i32) -> i32 {
        let n = n.min(6);
        let options = 2_i32.pow(n as u32);

        let mut set = HashSet::from([options - 1]);
        for _ in 0..presses {
            let mut next_states = HashSet::new();
            for state in set {
                next_states.extend([
                    Self::flip(n, state, |_| true),
                    Self::flip(n, state, |x| x % 2 == 0),
                    Self::flip(n, state, |x| x % 2 != 0),
                    Self::flip(n, state, |x| (x - 1) % 3 == 0),
                ]);
            }
            set = next_states;
        }

        set.len() as i32
    }

    fn flip(digit: i32, num: i32, condition: fn(i32) -> bool) -> i32 {
        let mut new_num = 0;
        for i in (0..digit).rev() {
            let state = num >> i & 1;
            let new_state = if condition(i + 1) {
                (state + 1) % 2
            } else {
                state
            };
            new_num = new_num * 2 + new_state;
        }
        new_num
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let n: i32 = 1;
        let presses: i32 = 1;
        assert_eq!(Solution::flip_lights(n, presses), 2);
    }

    #[test]
    fn case2() {
        let n: i32 = 2;
        let presses: i32 = 1;
        assert_eq!(Solution::flip_lights(n, presses), 3);
    }
}
