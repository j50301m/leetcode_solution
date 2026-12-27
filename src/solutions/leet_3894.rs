struct Solution {}

impl Solution {
    pub fn traffic_signal(timer: i32) -> String {
        if timer == 0 {
            return "Green".to_string();
        } else if timer == 30 {
            return "Orange".to_string();
        } else if timer > 30 && timer <= 90 {
            return "Red".to_string();
        }
        return "Invalid".to_string();
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let timer: i32 = 60;
        assert_eq!(Solution::traffic_signal(timer), "Red".to_string());
    }
}
