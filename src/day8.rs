use std::collections::HashMap;

fn parse(input: &str) -> (String, usize, usize) {
    let c = input
        .lines()
        .map(|l| l.split_whitespace().last().unwrap())
        .collect::<Vec<_>>();
    (
        c[0].to_owned(),
        c[1].parse::<usize>().unwrap(),
        c[2].parse::<usize>().unwrap(),
    )
}

fn char_at(pos: usize, map: &mut HashMap<usize, char>, seed_len: usize) -> char {
    if let Some(c) = map.get(&pos) {
        return *c;
    }
    let iter_start = |x: usize| seed_len + (x.saturating_mul(x + 1) / 2);

    let this_pos_iteration = binary_search_range_min(1, pos, &|x| pos <= iter_start(x));
    let diff = iter_start(this_pos_iteration) - pos;
    let c = char_at(this_pos_iteration + diff, map, seed_len);
    map.insert(pos, c);
    c
}

fn binary_search_range_min(l: usize, r: usize, res: &dyn Fn(usize) -> bool) -> usize {
    let mut l = l;
    let mut r = r;
    if res(l) {
        return l;
    }

    while l + 1 < r {
        let m = l.saturating_add(r) / 2;
        let v = res(m);
        if v == false {
            l = m;
        } else {
            r = m;
        }
    }
    return r;
}

#[aoc(day8, part1)]
pub fn part1(input: &str) -> String {
    let (input, start, length) = parse(input);

    let mut hm = HashMap::new();
    for (i, c) in input.chars().enumerate() {
        hm.insert(i + 1, c);
    }
    (start..start + length)
        .map(|x| char_at(x, &mut hm, input.len()))
        .collect()
}

#[aoc(day8, part2)]
pub fn part2(input: &str) -> String {
    let (input, start, length) = parse(input);
    let start = start + 100000000000000;
    let mut hm = HashMap::new();
    for (i, c) in input.chars().enumerate() {
        hm.insert(i + 1, c);
    }
    (start..start + length)
        .map(|x| char_at(x, &mut hm, input.len()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    const TESTLIST: &str = "Seed: abcde
Password start: 60
Password length: 8";
    #[test]
    fn sample1() {
        assert_eq!(part1(TESTLIST), "dceacbed");
        assert_eq!(part2(TESTLIST), "edebcaac");
    }
}
