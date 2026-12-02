fn map_val(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    }
}

#[aoc(day2, part1)]
pub fn part1(input: &str) -> i32 {
    let mut pos = 0;
    let mut total = 0;
    for c in input.chars().map(|x| map_val(x)) {
        let dist = (c - pos + 6) % 6;
        total += if dist > 0 { dist } else { 6 };
        pos = c;
    }
    total
}

#[aoc(day2, part2)]
pub fn part2(input: &str) -> i32 {
    let mut counts = [0i32; 6];
    for c in input.chars().map(|x| map_val(x)) {
        counts[c as usize] += 1;
    }
    let mut curpos = 0;
    let mut pos = 0;
    let mut total: i32 = 0;
    for _ in 0..6 {
        if counts[pos as usize] > 0 {
            total += (pos - curpos + 6) % 6;
            if curpos != pos {
                curpos = pos;
                counts[pos as usize] -= 1;
            }
        }
        total += 6 * counts[pos as usize];
        pos = (pos + 5) % 6;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    const TESTLIST: &str = "obbvb";
    #[test]
    fn sample1() {
        assert_eq!(part1(TESTLIST), 16);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
