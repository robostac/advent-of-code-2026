use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Joint {
    UpDown,
    LeftRight,
    RightDown,
    LeftDown,
    UpRight,
    LeftUp,
    Unknown,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Direction {
    Up = 1,
    Down = 2,
    Left = 4,
    Right = 8,
}

impl Direction {
    fn value(&self) -> u8 {
        *self as u8
    }

    fn vector(&self) -> (i64, i64) {
        match self {
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
            Direction::Up => (0, -1),
        }
    }

    fn opposite(&self) -> Direction {
        match self {
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Up => Direction::Down,
            Direction::Right => Direction::Left,
        }
    }
}

impl Joint {
    fn cost(&self) -> i64 {
        match self {
            Joint::Blocked => 0,
            Joint::LeftDown => 7,
            Joint::LeftRight => 3,
            Joint::UpDown => 2,
            Joint::RightDown => 5,
            Joint::LeftUp => 13,
            Joint::Unknown => 0,
            Joint::UpRight => 11,
        }
    }
    //UDLR

    fn connections_mask(&self) -> Option<u8> {
        match self {
            Joint::Blocked => Some(0),
            Joint::LeftDown => Some(Direction::Left.value() | Direction::Down.value()),
            Joint::LeftRight => Some(Direction::Left.value() | Direction::Right.value()),
            Joint::UpDown => Some(Direction::Up.value() | Direction::Down.value()),
            Joint::RightDown => Some(Direction::Right.value() | Direction::Down.value()),
            Joint::LeftUp => Some(Direction::Left.value() | Direction::Up.value()),
            Joint::Unknown => None,
            Joint::UpRight => Some(Direction::Up.value() | Direction::Right.value()),
        }
    }
}

fn options(hm: &HashMap<(i64, i64), Joint>, x: i64, y: i64) -> Vec<Joint> {
    let mut connect_mask = 0;
    let mut block_mask = 0;

    for d in [
        Direction::Down,
        Direction::Up,
        Direction::Right,
        Direction::Left,
    ] {
        let dd = d.vector();
        let np = (x + dd.0, y + dd.1);
        let cc = hm.get(&np).unwrap_or(&Joint::Blocked);
        if let Some(m) = cc.connections_mask() {
            let m = m & d.opposite().value();
            if m > 0 {
                connect_mask |= d.value();
            } else {
                block_mask |= d.value();
            }
        }
    }
    [
        Joint::LeftDown,
        Joint::LeftRight,
        Joint::LeftUp,
        Joint::RightDown,
        Joint::UpDown,
        Joint::UpRight,
    ]
    .iter()
    .cloned()
    .filter(|x| {
        (x.connections_mask().unwrap() & block_mask) == 0
            && (x.connections_mask().unwrap() & connect_mask) == connect_mask
    })
    .collect()
}

fn easy_solve(mut hm: HashMap<(i64, i64), Joint>) -> HashMap<(i64, i64), Joint> {
    let mut next = hm.keys().cloned().collect::<Vec<_>>();

    while let Some(p) = next.pop() {
        if hm[&p] != Joint::Unknown {
            continue;
        }
        let opt = options(&hm, p.0, p.1);
        if opt.len() == 1 {
            hm.insert(p, opt[0]);
            for d in [
                Direction::Down,
                Direction::Up,
                Direction::Right,
                Direction::Left,
            ] {
                let dd = d.vector();
                let np = (p.0 + dd.0, p.1 + dd.1);
                if let Some(Joint::Unknown) = hm.get(&np) {
                    next.push(np);
                }
            }
        }
    }
    hm
}

#[aoc(day9, part1)]
pub fn part1(input: &str) -> i64 {
    let input = parse_input(input);
    let hm = easy_solve(input);
    hm.iter()
        .map(|(p, c)| {
            let vv = c.cost();
            let pcost = p.0 * 1000 + p.1 + 1;
            vv * pcost
        })
        .sum::<i64>()
}

fn path_len(
    hm: &HashMap<(i64, i64), Joint>,
    tgtx: i64,
    tgty: i64,
    cx: i64,
    cy: i64,
    prev_x: i64,
    prev_y: i64,
) -> Option<usize> {
    let cj = *hm.get(&(cx, cy)).unwrap();
    if cj == Joint::Unknown {
        return None;
    }
    let cm = cj.connections_mask().unwrap();
    for d in [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ] {
        if cm & d.value() > 0 {
            let dv = d.vector();
            let nx = dv.0 + cx;
            let ny = dv.1 + cy;
            if nx != prev_x || ny != prev_y {
                if nx == tgtx && ny == tgty {
                    return Some(1);
                }
                if let Some(plen) = path_len(hm, tgtx, tgty, nx, ny, cx, cy) {
                    return Some(plen + 1);
                }
            }
        }
    }
    return None;
}

fn parse_input(input: &str) -> HashMap<(i64, i64), Joint> {
    let mut hm = HashMap::new();

    for (y, l) in input.lines().enumerate() {
        for (x, c) in l.chars().enumerate() {
            let cc = match c {
                '|' => Joint::UpDown,
                '-' => Joint::LeftRight,
                'J' => Joint::LeftUp,
                'L' => Joint::UpRight,
                'F' => Joint::RightDown,
                '7' => Joint::LeftDown,
                '#' => Joint::Blocked,
                _ => Joint::Unknown,
            };
            let p = (x as i64, y as i64);

            hm.insert(p, cc);
        }
    }
    hm
}

fn square_solve(mut hm: HashMap<(i64, i64), Joint>) -> HashMap<(i64, i64), Joint> {
    loop {
        //need to loop until we stop seeing changes as changes can affect more than the adjacent square now
        let mut changes = false;
        let mut next = hm
            .iter()
            .filter_map(|(p, v)| if *v == Joint::Unknown { Some(*p) } else { None })
            .collect::<Vec<_>>();
        while let Some(p) = next.pop() {
            if hm[&p] != Joint::Unknown {
                continue;
            }
            let mut opt = options(&hm, p.0, p.1);

            if opt.len() == 2 {
                let mut invalid = None;

                //check for loops

                for (i, j) in opt.iter().enumerate() {
                    hm.insert(p, *j);
                    for d in [
                        Direction::Down,
                        Direction::Up,
                        Direction::Right,
                        Direction::Left,
                    ] {
                        let dd = d.vector();
                        let np = (p.0 + dd.0, p.1 + dd.1);
                        if let Some(Joint::Unknown) = hm.get(&np)
                            && (d.value() & j.connections_mask().unwrap()) > 0
                        {
                            let oo = options(&hm, np.0, np.1);
                            if oo.len() == 1 {
                                hm.insert(np, oo[0]);
                                //if this creates a cycle it's a bad choice - the final cycle will be forced
                                if let Some(_plen) = path_len(&hm, np.0, np.1, np.0, np.1, -1, -1) {
                                    invalid = Some(i);
                                }
                                hm.insert(np, Joint::Unknown);
                            }
                        }
                    }
                }

                hm.insert(p, Joint::Unknown);
                if let Some(i) = invalid {
                    opt.remove(i);
                }
            }

            if opt.len() == 1 {
                hm.insert(p, opt[0]);
                for d in [
                    Direction::Down,
                    Direction::Up,
                    Direction::Right,
                    Direction::Left,
                ] {
                    let dd = d.vector();
                    let np = (p.0 + dd.0, p.1 + dd.1);
                    if let Some(Joint::Unknown) = hm.get(&np) {
                        next.push(np);
                        changes = true;
                    }
                }
            }
        }
        if !changes {
            break;
        }
    }
    hm
}

#[aoc(day9, part2)]
pub fn part2(input: &str) -> i64 {
    let hm = parse_input(input);
    let hm = square_solve(hm); //this probably shouldn't be enough to solve it
    hm.iter()
        .map(|(p, c)| {
            let vv = c.cost();
            let pcost = p.0 * 1000 + p.1 + 1;
            vv * pcost
        })
        .sum::<i64>()
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    const TESTLIST: &str = "...#..
......
F...F.
L..7..
......
...#..";

    const TESTLIST2: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
    #[test]
    fn sample1() {
        assert_eq!(part1(TESTLIST), 290521);
        assert_eq!(part2(TESTLIST), 662985);
    }

    #[test]
    fn sample2() {
        assert_eq!(part1(TESTLIST2), 1853455);
        assert_eq!(part2(TESTLIST2), 2663193);
    }
}
