struct Solution {}

impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut indies = vec![None; 1000001];
        for (idx, &num) in nums.iter().enumerate() {
            indies[num as usize] = Some(idx);
        }

        for op in operations.into_iter() {
            let (old, new) = (op[0] as usize, op[1]);
            let idx = indies[old].take().unwrap();
            nums[idx] = new;
            indies[new as usize] = Some(idx);
        }

        nums
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let nums: Vec<i32> = vec![1, 2, 4, 6];
        let operations: Vec<Vec<i32>> = vec![vec![1, 3], vec![4, 7], vec![6, 1]];
        assert_eq!(Solution::array_change(nums, operations), vec![3, 2, 7, 1]);
    }
}
