use std::collections::HashMap;

struct Solution {}

impl Solution {
    pub fn find_itinerary(tickets: Vec<Vec<String>>) -> Vec<String> {
        let mut graph = HashMap::new();
        let mut balance = HashMap::new();

        for ticket in tickets.iter() {
            let (from, to) = (&ticket[0], &ticket[1]);
            graph.entry(from).or_insert(Vec::new()).push(to);
            *balance.entry(from).or_insert(0) -= 1;
            *balance.entry(to).or_insert(0) += 1;
        }
        for (_, v) in graph.iter_mut() {
            v.sort_by(|a, b| b.cmp(a));
        }

        let fallback = String::from("JFK");
        let start = balance
            .iter()
            .find_map(|(k, v)| (*v == -1).then_some(*k))
            .unwrap_or(&fallback);

        let mut stack = vec![start];
        let mut reverse_paths = Vec::with_capacity(tickets.len() + 1);
        while let Some(&node) = stack.last() {
            if let Some(next) = graph.get_mut(node).and_then(Vec::pop) {
                stack.push(next);
            } else {
                stack.pop();
                reverse_paths.push(node);
            }
        }

        reverse_paths.reverse();
        reverse_paths.iter().map(|&x| x.to_string()).collect()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn tickets(pairs: &[[&str; 2]]) -> Vec<Vec<String>> {
        pairs
            .iter()
            .map(|[from, to]| vec![from.to_string(), to.to_string()])
            .collect()
    }

    #[test]
    fn case1() {
        let input = tickets(&[
            ["MUC", "LHR"],
            ["JFK", "MUC"],
            ["SFO", "SJC"],
            ["LHR", "SFO"],
        ]);
        assert_eq!(
            Solution::find_itinerary(input),
            vec!["JFK", "MUC", "LHR", "SFO", "SJC"]
        );
    }

    #[test]
    fn case2() {
        let input = tickets(&[
            ["JFK", "SFO"],
            ["JFK", "ATL"],
            ["SFO", "ATL"],
            ["ATL", "JFK"],
            ["ATL", "SFO"],
        ]);
        assert_eq!(
            Solution::find_itinerary(input),
            vec!["JFK", "ATL", "JFK", "SFO", "ATL", "SFO"]
        );
    }

    #[test]
    fn dead_end_must_go_last() {
        let input = tickets(&[["JFK", "KUL"], ["JFK", "NRT"], ["NRT", "JFK"]]);
        assert_eq!(
            Solution::find_itinerary(input),
            vec!["JFK", "NRT", "JFK", "KUL"]
        );
    }

    #[test]
    fn duplicate_tickets() {
        let input = tickets(&[["JFK", "ATL"], ["ATL", "JFK"], ["JFK", "ATL"]]);
        assert_eq!(
            Solution::find_itinerary(input),
            vec!["JFK", "ATL", "JFK", "ATL"]
        );
    }
}
