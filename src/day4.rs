fn solve(bc: &str, ni: usize) -> bool {
    let mut test = vec!['?'; ni];
    for (i, c) in bc.chars().enumerate() {
        let nc = test[i % ni];
        if nc == c || c == '?' {
            continue;
        } else if nc == '?' {
            test[i % ni] = c;
        } else {
            return false;
        }
    }
    true
}

#[aoc(day4, part1)]
pub fn part1(input: &str) -> usize {
    let bars = input.lines().collect::<Vec<_>>();
    let mut total = 0;
    for b in bars {
        for z in 1..=b.len() {
            if solve(b, z) {
                total += z;
                break;
            }
        }
    }
    total
}

#[aoc(day4, part2)]
pub fn part2(input: &str) -> usize {
    let b: String = input
        .chars()
        .filter(|c| c.is_whitespace() == false)
        .collect();
    for z in 1..=b.len() {
        if solve(&b, z) {
            return z;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    const TESTLIST: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    const TESTLIST2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
    #[test]
    fn sample1() {
        assert_eq!(part1(TESTLIST), 16);
        assert_eq!(part2(TESTLIST2), 16);
    }
}
