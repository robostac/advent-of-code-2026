use std::collections::HashMap;

fn process(input: &str) -> Vec<(u64, u64)> {
    let mut hm = HashMap::new();
    for l in input.lines() {
        let f = l.parse::<u64>().unwrap();
        *hm.entry(f).or_insert(0) += 1;
    }
    let mut v = hm.into_iter().collect::<Vec<_>>();
    v.sort_by_key(|x| x.1);
    v
}

#[aoc(day1, part1)]
pub fn part1(input: &str) -> u64 {
    let mut v = process(input);
    v.reverse();
    v[0].0 * v[1].0 * v[2].0
}

#[aoc(day1, part2)]
pub fn part2(input: &str) -> u64 {
    let mut v = process(input);
    v[0].0 * v[1].0 * v[2].0
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    const TESTLIST: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    #[test]
    fn sample1() {
        assert_eq!(part1(TESTLIST), 186276);
        assert_eq!(part2(TESTLIST), 193050);
    }
}
