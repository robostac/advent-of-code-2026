use std::collections::HashSet;

fn process(input: &str) -> (HashSet<(i64, i64)>, i64) {
    let mut hm = HashSet::new();
    let mut max = 0;
    for (y, l) in input.lines().enumerate() {
        for (x, c) in l.chars().enumerate() {
            if c == '#' {
                hm.insert((x as i64, y as i64));
            }
            max = max.max(x);
        }
        max = max.max(y);
    }
    (hm, max as i64)
}

#[aoc(day3, part1)]
pub fn part1(input: &str) -> u64 {
    let (grid, max) = process(input);
    let mut count = 0;
    for &(sx, sy) in grid.iter() {
        for l in 1..=max {
            if sx + l > max || sy + l > max {
                break;
            }
            let np = [(sx + l, sy), (sx, sy + l), (sx + l, sy + l)];
            if np.iter().all(|p| grid.contains(p)) {
                count += 1;
            }
        }
    }
    count
}

#[aoc(day3, part2)]
pub fn part2(input: &str) -> u64 {
    let (mut grid, _) = process(input);
    let mut count = 0;
    let pp = grid.iter().cloned().collect::<Vec<_>>();
    for (sx, sy) in pp {
        grid.remove(&(sx, sy));
        for &(ex, ey) in grid.iter() {
            let dx = ex - sx;
            let dy = ey - sy;
            let np = [(ex - dy, ey + dx), (ex - dy - dx, ey + dx - dy)];
            if np.iter().all(|p| grid.contains(p)) {
                count += 1;
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    const TESTLIST: &str = "#.#.#
.....
#.#.#
.....
#.#.#";
    #[test]
    fn sample1() {
        assert_eq!(part1(TESTLIST), 5);
        assert_eq!(
            part2(
                "#######
#######
#######
#######
#######
#######
#######"
            ),
            196
        );
    }
}
