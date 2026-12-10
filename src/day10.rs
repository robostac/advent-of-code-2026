use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, VecDeque},
};

#[derive(Debug, PartialEq, Eq)]
enum Tile {
    Robot,
    Shelter,
    Path,
}

fn dist_from_shelter(
    grid: &HashMap<(i64, i64), Tile>,
    shelter: (i64, i64),
) -> (HashMap<(i64, i64), i64>, Vec<(i64, i64)>) {
    let mut visit = HashMap::new();
    let mut next = VecDeque::new();
    next.push_back((shelter, 0));
    visit.insert(shelter, 0);
    let mut robots = Vec::new();
    while let Some((p, plen)) = next.pop_front() {
        for d in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let np = (p.0 + d.0, p.1 + d.1);
            if visit.contains_key(&np) == false
                && let Some(t) = grid.get(&np)
            {
                visit.insert(np, plen + 1);
                if *t == Tile::Robot {
                    robots.push(np);
                }

                next.push_back((np, plen + 1));
            }
        }
    }
    (visit, robots)
}

#[aoc_generator(day10)]
fn parse(input: &str) -> Vec<(HashMap<(i64, i64), i64>, Vec<(i64, i64)>)> {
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
    let mut answer = Vec::new();

    for r in regions {
        let mut robots = Vec::new();
        let mut hm = HashMap::new();
        for s in r.iter().filter(|x| *x.1 == Tile::Shelter) {
            let (a, b) = dist_from_shelter(&r, *s.0);
            robots.extend(b.into_iter());
            hm.extend(a.into_iter());
        }
        answer.push((hm, robots));
    }
    answer
}

fn key(x: i64, y: i64) -> u128 {
    (x + (y * 500)) as u128
}

fn val(robots: &[(i64, i64)]) -> u128 {
    robots
        .iter()
        .enumerate()
        .map(|(i, x)| key(x.0, x.1) << (i * 20))
        .sum()
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct AStarNode {
    position: Vec<(i64, i64)>,
    g: i64,
    h: i64,
    position_hash: u128,
}

impl AStarNode {
    fn cost(&self) -> i64 {
        return self.g + self.h;
    }

    fn new_state(grid: &HashMap<(i64, i64), i64>, robots: &Vec<(i64, i64)>, g: i64) -> Self {
        AStarNode {
            position: robots.clone(),
            g: g,
            h: robots.iter().map(|x| grid[x]).max().unwrap(),
            position_hash: val(&robots),
        }
    }
}

impl Ord for AStarNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost()
            .cmp(&self.cost())
            .then_with(|| self.position_hash.cmp(&other.position_hash))
    }
}

impl PartialOrd for AStarNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn solve_group_astar(grid: &HashMap<(i64, i64), i64>, robots: &Vec<(i64, i64)>) -> i64 {
    let mut heap = BinaryHeap::new();
    let mut visit = HashMap::new();
    let start = AStarNode::new_state(grid, robots, 0);
    visit.insert(start.position_hash, start.g);
    heap.push(start);
    while let Some(asn) = heap.pop() {
        if asn.h == 0 {
            return asn.g;
        }
        for d in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let mut nr = asn.position.clone();
            for r in nr.iter_mut() {
                let np = (r.0 + d.0, r.1 + d.1);
                if grid.contains_key(&np) {
                    *r = np;
                }
            }
            let nasn = AStarNode::new_state(grid, &nr, asn.g + 1);
            if *visit.get(&nasn.position_hash).unwrap_or(&i64::MAX) > nasn.g {
                visit.insert(nasn.position_hash, nasn.g);
                heap.push(nasn);
            }
        }
    }
    0
}

#[aoc(day10, part1)]
pub fn part1(regions: &Vec<(HashMap<(i64, i64), i64>, Vec<(i64, i64)>)>) -> i64 {
    let mut total = 1;
    for (reg, robots) in regions {
        let mut reg_total = 0;
        for rob in robots {
            reg_total += reg[rob];
        }
        total *= reg_total;
    }
    total
}

#[aoc(day10, part2)]
pub fn part2(regions: &Vec<(HashMap<(i64, i64), i64>, Vec<(i64, i64)>)>) -> i64 {
    let mut total = 1;
    for reg in regions {
        let mut reg_total = 0;
        reg_total += solve_group_astar(&reg.0, &reg.1);
        total *= reg_total;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::{parse, part1, part2};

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
        assert_eq!(part1(&parse(TESTLIST)), 48384);
        assert_eq!(part2(&parse(TESTLIST)), 21 * 16 * 34);
    }
}
