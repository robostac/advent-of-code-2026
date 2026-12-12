use std::collections::{HashMap, VecDeque};

struct Grid {
    dimension: i64,
    recurse: HashMap<char, HashMap<(i64, i64), char>>,
    mundane: HashMap<char, HashMap<(i64, i64), bool>>,
    entry: Vec<(i64, i64)>,
}

fn process(input: &str) -> Grid {
    let mut grid = Grid {
        dimension: 0,
        recurse: HashMap::new(),
        mundane: HashMap::new(),
        entry: Vec::new(),
    };

    for l in input.split("Room") {
        if let Some((idx, map)) = l.split_once(":") {
            let c = map.split_ascii_whitespace().collect::<Vec<_>>();
            let code = idx.chars().nth(2).unwrap();
            grid.dimension = c.len() as i64 / 2;
            let mut recursive = HashMap::new();
            let mut mundane = HashMap::new();
            for (y, s) in c[..grid.dimension as usize].iter().enumerate() {
                for (x, c) in s.chars().enumerate() {
                    recursive.insert((x as i64, y as i64), c);
                }
            }
            for (y, s) in c[grid.dimension as usize..].iter().enumerate() {
                for (x, c) in s.chars().enumerate() {
                    if c == '.' {
                        mundane.insert((x as i64, y as i64), true);
                    }
                }
            }
            grid.mundane.insert(code, mundane);
            grid.recurse.insert(code, recursive);
        }
    }
    grid.entry = vec![
        (grid.dimension / 2, grid.dimension - 1),
        (grid.dimension / 2, 0),
        (grid.dimension - 1, grid.dimension / 2),
        (0, grid.dimension / 2),
    ];
    grid
}

fn solve_mundane(
    entrance_dir: DIRECTION,
    m: &HashMap<(i64, i64), bool>,
    grid: &Grid,
) -> [Option<i64>; 4] {
    let mut c = [None; 4];

    let entrance = grid.entry[entrance_dir as usize];
    let mut bfs = VecDeque::new();
    let mut visit = HashMap::new();
    bfs.push_back((entrance, 0));
    visit.insert(entrance, 0);
    while let Some(p) = bfs.pop_front() {
        for d in [
            DIRECTION::LEFT,
            DIRECTION::UP,
            DIRECTION::DOWN,
            DIRECTION::RIGHT,
        ] {
            let dv = d.vector();
            let np = (p.0.0 + dv.0, p.0.1 + dv.1);
            let can_exit = d.opposite() as usize;
            if p.0 == grid.entry[can_exit] {
                let new_dist = p.1;
                let v = c[d as usize].unwrap_or(i64::MAX);
                if new_dist < v {
                    c[d as usize] = Some(new_dist);
                }
            }
            if m.contains_key(&np) {
                let dist = *visit.get(&np).unwrap_or(&i64::MAX);
                if p.1 + 1 >= dist {
                    continue;
                }
                bfs.push_back((np, p.1 + 1));
                visit.insert(np, p.1 + 1);
            }
        }
    }

    c
}

fn solve_room(
    room: (char, usize),
    memo: &mut HashMap<(DIRECTION, char, usize), [Option<i64>; 4]>,
    direction: DIRECTION,
    grid: &Grid,
) -> [Option<i64>; 4] {
    let key = (direction, room.0, room.1);
    if let Some(c) = memo.get(&key) {
        return *c;
    }
    let mut c = [None; 4];
    if room.1 == 0 {
        c = solve_mundane(direction, &grid.mundane[&room.0], &grid)
    } else {
        let entrance = grid.entry[direction as usize];
        let mut bfs = VecDeque::new();
        let mut visit = HashMap::new();
        bfs.push_back((entrance, direction, 0));
        visit.insert((entrance, direction), 0);
        let map = &grid.recurse[&room.0];
        while let Some(p) = bfs.pop_front() {
            let distances = solve_room((map[&p.0], room.1 - 1), memo, p.1, grid);

            for d in [
                DIRECTION::LEFT,
                DIRECTION::UP,
                DIRECTION::DOWN,
                DIRECTION::RIGHT,
            ] {
                if let Some(next_dist) = distances[d as usize] {
                    let can_exit = d.opposite() as usize;
                    if p.0 == grid.entry[can_exit] {
                        let new_dist = p.2 + next_dist;
                        let v = c[d as usize].unwrap_or(i64::MAX);
                        if new_dist < v {
                            c[d as usize] = Some(new_dist);
                        }
                    }
                    let dv = d.vector();
                    let np = (p.0.0 + dv.0, p.0.1 + dv.1);
                    if map.contains_key(&np) {
                        let new_dist = p.2 + next_dist + 1;
                        let dist = *visit.get(&(np, d)).unwrap_or(&i64::MAX);
                        if new_dist >= dist {
                            continue;
                        }
                        bfs.push_back((np, d, new_dist));
                        visit.insert((np, d), new_dist);
                    }
                }
            }
        }
    }
    memo.insert(key, c);
    c
}
#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
enum DIRECTION {
    UP = 0,
    DOWN = 1,
    LEFT = 2,
    RIGHT = 3,
}

impl DIRECTION {
    fn vector(self) -> (i64, i64) {
        match self {
            DIRECTION::DOWN => (0, 1),
            DIRECTION::LEFT => (-1, 0),
            DIRECTION::RIGHT => (1, 0),
            DIRECTION::UP => (0, -1),
        }
    }

    fn opposite(&self) -> DIRECTION {
        match self {
            DIRECTION::DOWN => DIRECTION::UP,
            DIRECTION::LEFT => DIRECTION::RIGHT,
            DIRECTION::UP => DIRECTION::DOWN,
            DIRECTION::RIGHT => DIRECTION::LEFT,
        }
    }
}

fn solve(input: &Grid, recurse: usize) -> i64 {
    let mut memo = HashMap::new();

    solve_room(('T', recurse), &mut memo, DIRECTION::RIGHT, input)[DIRECTION::RIGHT as usize]
        .unwrap()
}

#[aoc(day12, part1)]
pub fn part1(input: &str) -> i64 {
    let g = process(input);
    //this needs to be 9 because we're wanting to do 8 expansions inside
    solve(&g, 9)
}

#[cfg(test)]
mod tests {
    use super::{process, solve};

    const TESTLIST: &str = "Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##";
    #[test]
    fn sample1() {
        let g = process(TESTLIST);
        assert_eq!(solve(&g, 1), 40);
        assert_eq!(solve(&g, 2), 222);
        assert_eq!(solve(&g, 9), 19472200);
    }
}
