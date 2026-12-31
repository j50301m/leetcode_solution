struct Solution {}

impl Solution {
    pub fn find_center(edges: Vec<Vec<i32>>) -> i32 {
        let (n1, n2) = (edges[0][0], edges[0][1]);
        let (n3, n4) = (edges[1][0], edges[1][1]);
        if n1 == n3 || n1 == n4 {
            return n1;
        }
        return n2;
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let edges: Vec<Vec<i32>> = vec![vec![1, 2], vec![2, 3], vec![4, 2]];
        assert_eq!(Solution::find_center(edges), 2);
    }
}
