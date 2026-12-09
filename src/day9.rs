use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq)]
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

    fn from_mask(mask: u8) -> Joint {
        match mask {
            0b1100 => Joint::LeftRight,
            0b0011 => Joint::UpDown,
            0b0101 => Joint::LeftUp,
            0b1001 => Joint::UpRight,
            0b0110 => Joint::LeftDown,
            0b1010 => Joint::RightDown,

            _ => panic!("Unknown mask {:b}", mask),
        }
    }
}

#[aoc(day9, part1)]
pub fn part1(input: &str) -> i64 {
    let mut hm = HashMap::new();
    let mut next = Vec::new();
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
            if cc == Joint::Unknown {
                next.push(p);
            }
            hm.insert(p, cc);
        }
    }
    while let Some(p) = next.pop() {
        let mut connect_mask = 0;
        let mut block_mask = 0;
        if hm[&p] != Joint::Unknown {
            continue;
        }
        for d in [
            Direction::Down,
            Direction::Up,
            Direction::Right,
            Direction::Left,
        ] {
            let dd = d.vector();
            let np = (p.0 + dd.0, p.1 + dd.1);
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
        let m;
        if connect_mask.count_ones() == 2 {
            m = connect_mask;
        } else if block_mask.count_ones() == 2 {
            m = (!block_mask) & 0xF;
        } else {
            m = 0;
        }
        if m > 0 {
            hm.insert(p, Joint::from_mask(m));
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
    hm.iter()
        .map(|(p, c)| {
            let vv = c.cost();
            let pcost = p.0 * 1000 + p.1 + 1;
            vv * pcost
        })
        .sum::<i64>()
}

#[aoc(day9, part2)]
pub fn part2(input: &str) -> u64 {
    0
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
    #[test]
    fn sample1() {
        assert_eq!(part1(TESTLIST), 290521);
        assert_eq!(part2(TESTLIST), 0);
    }
}
