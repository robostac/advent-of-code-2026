use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, PartialEq, Eq)]
enum Tile {
    Robot,
    Shelter,
    Path,
}

fn parse(input: &str) -> Vec<HashMap<(i64, i64), Tile>> {
    let mut regions = Vec::new();
    regions.push(HashMap::new());

    for (y, l) in input.lines().enumerate() {
        if l.len() == 0 {
            regions.push(HashMap::new());
        } else {
            let hm = regions.last_mut().unwrap();
            for (x, c) in l.chars().enumerate() {
                let p = (x as i64, y as i64);
                if c == '@' {
                    hm.insert(p, Tile::Robot);
                } else if c == 'S' {
                    hm.insert(p, Tile::Shelter);
                } else if c == '.' {
                    hm.insert(p, Tile::Path);
                }
            }
        }
    }
    regions
}

fn solve_single(grid: &HashMap<(i64, i64), Tile>, robot: (i64, i64)) -> i64 {
    let mut visit = HashSet::new();
    let mut next = VecDeque::new();
    next.push_back((robot, 0));
    visit.insert(robot);
    while let Some((p, plen)) = next.pop_front() {
        for d in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let np = (p.0 + d.0, p.1 + d.1);
            if visit.insert(np)
                && let Some(t) = grid.get(&np)
            {
                if *t == Tile::Robot {
                    panic!("Multiple robot collision");
                }
                if *t == Tile::Shelter {
                    return plen + 1;
                }
                next.push_back((np, plen + 1));
            }
        }
    }
    0
}

fn key(x: i64, y: i64, r: usize) -> u128 {
    (r as i64 * 1000 * 1000 + (x + (y * 1000))) as u128
}

fn val(robots: &[(i64, i64)]) -> u128 {
    robots
        .iter()
        .enumerate()
        .map(|(i, x)| key(x.0, x.1, 0) << (i * 20))
        .sum()
}

// println!("{:?} {}", p, plen);

fn solve_group(grid: &HashMap<(i64, i64), Tile>, robots: &Vec<(i64, i64)>) -> i64 {
    let mut visit = HashSet::new();
    let mut next = VecDeque::new();
    next.push_back((robots.clone(), 0));
    visit.insert(val(&robots));

    while let Some((p, plen)) = next.pop_front() {
        for d in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let mut shelters = 0;
            let mut nr = p.clone();
            for r in nr.iter_mut() {
                let np = (r.0 + d.0, r.1 + d.1);
                if let Some(t) = grid.get(&np) {
                    if *t == Tile::Shelter {
                        shelters += 1;
                    }
                    *r = np;
                } else if grid.get(r) == Some(&Tile::Shelter) {
                    shelters += 1;
                }
            }

            if shelters == robots.len() {
                return plen + 1;
            }

            if visit.insert(val(&nr)) {
                next.push_back((nr, plen + 1));
            }
        }
    }
    0
}

#[aoc(day10, part1)]
pub fn part1(input: &str) -> i64 {
    let regions = parse(input);
    let mut total = 1;
    for reg in regions {
        let mut reg_total = 0;
        for rob in reg.iter().filter(|x| *x.1 == Tile::Robot) {
            reg_total += solve_single(&reg, *rob.0);
        }
        total *= reg_total;
    }
    total
}

#[aoc(day10, part2)]
pub fn part2(input: &str) -> i64 {
    let regions = parse(input);
    let mut total = 1;
    for reg in regions {
        let mut reg_total = 0;
        let robots = reg
            .iter()
            .filter(|x| *x.1 == Tile::Robot)
            .map(|x| *x.0)
            .collect::<Vec<_>>();
        reg_total += solve_group(&reg, &robots);
        println!("{}", reg_total);
        total *= reg_total;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    const TESTLIST: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
    #[test]
    fn sample1() {
        assert_eq!(part1(TESTLIST), 48384);
        assert_eq!(part2(TESTLIST), 21 * 16 * 34);
    }
}
