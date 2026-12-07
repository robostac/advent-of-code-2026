use num_rational::Ratio;
use std::collections::HashMap;

type Q = Ratio<i128>; // exact fractions, so loops solve without rounding

#[derive(Debug)]
enum Position {
    From(String, (i64, i64)),
    Between(String, String),
    At((i64, i64)),
}

fn coord(input: &str) -> (i64, i64) {
    let (a, b) = input.split_once(',').unwrap();
    (a.parse::<i64>().unwrap(), b.parse::<i64>().unwrap())
}

fn process(input: &str) -> Vec<(String, Position)> {
    let mut pos = Vec::new();
    for l in input.lines() {
        let c = l.split_ascii_whitespace().collect::<Vec<_>>();
        let pp = match c[2] {
            "at" => Position::At(coord(c[3])),
            "between" => Position::Between(c[5].to_owned(), c[3].to_owned()),
            _ => Position::From(c[4].to_owned(), coord(c[2])),
        };
        pos.push((c[0].to_owned(), pp));
    }
    pos
}

fn check_between(
    a: &str,
    b: &str,
    c: &str,
    hm: &HashMap<String, (i64, i64)>,
) -> Option<(String, (i64, i64))> {
    if let Some(bb) = hm.get(b)
        && let Some(cc) = hm.get(c)
    {
        return Some((a.to_owned(), ((bb.0 + cc.0) / 2, (bb.1 + cc.1) / 2)));
    }

    if let Some(aa) = hm.get(a)
        && let Some(cc) = hm.get(c)
    {
        let nx = aa.0 - (cc.0 - aa.0);
        let ny = aa.1 - (cc.1 - aa.1);
        return Some((b.to_owned(), (nx, ny)));
    }
    if let Some(aa) = hm.get(a)
        && let Some(bb) = hm.get(b)
    {
        let nx = aa.0 - (bb.0 - aa.0);
        let ny = aa.1 - (bb.1 - aa.1);
        return Some((c.to_owned(), (nx, ny)));
    }
    None
}

fn check_from(
    a: &str,
    b: &str,
    p: &(i64, i64),
    hm: &HashMap<String, (i64, i64)>,
) -> Option<(String, (i64, i64))> {
    if let Some(pp) = hm.get(b) {
        return Some((a.to_owned(), (pp.0 + p.0, pp.1 + p.1)));
    }
    if let Some(pp) = hm.get(a) {
        return Some((b.to_owned(), (pp.0 - p.0, pp.1 - p.1)));
    }
    None
}

/// Solve the lines that propagation couldn't, all at once.
///
/// Each line becomes a linear equation (the same shape for x and y):
///   `P is at x,y`          ->  P          = (x, y)
///   `P is dx,dy from A`    ->  P - A      = (dx, dy)
///   `P is between A and B` ->  2P - A - B = 0
/// Points already in `known` are moved to the right-hand side as constants.
/// Gauss-Jordan elimination then closes every loop at once.
fn solve_system(
    lines: &[(String, Position)],
    known: &HashMap<String, (i64, i64)>,
    target: &str,
) -> Option<(i64, i64)> {
    let q = |v: i64| Q::from_integer(v as i128);

    // Build each equation as (unknown name, coefficient) terms = (cx, cy).
    let mut ids: HashMap<&str, usize> = HashMap::new();
    let mut eqs = Vec::new();
    for (id, pos) in lines {
        let (terms, (cx, cy)): (Vec<(&str, i64)>, (i64, i64)) = match pos {
            Position::At(p) => (vec![(id, 1)], *p),
            Position::Between(a, b) => (vec![(id, 2), (a, -1), (b, -1)], (0, 0)),
            Position::From(a, d) => (vec![(id, 1), (a, -1)], *d),
        };
        let mut c = [q(cx), q(cy)];
        let mut row = Vec::new();
        for (name, k) in terms {
            if let Some(&(vx, vy)) = known.get(name) {
                c[0] -= q(k * vx);
                c[1] -= q(k * vy);
            } else {
                let next = ids.len();
                row.push((*ids.entry(name).or_insert(next), q(k)));
            }
        }
        eqs.push((row, c));
    }
    let n = ids.len();
    let col = *ids.get(target)?;

    // Augmented matrix: one column per unknown, then the x and y constants.
    let mut m: Vec<Vec<Q>> = eqs
        .into_iter()
        .map(|(terms, c)| {
            let mut row = vec![q(0); n + 2];
            for (j, k) in terms {
                row[j] += k;
            }
            row[n..].copy_from_slice(&c);
            row
        })
        .collect();

    // Gauss-Jordan elimination. Exact arithmetic, so any nonzero pivot works.
    let (mut r, mut pivot_row) = (0, vec![None; n]);
    for j in 0..n {
        let Some(p) = (r..m.len()).find(|&i| *m[i][j].numer() != 0) else {
            continue;
        };
        m.swap(r, p);
        let pv = m[r][j];
        m[r].iter_mut().for_each(|v| *v /= pv);
        let pr = m[r].clone();
        for (i, row) in m.iter_mut().enumerate() {
            let f = row[j];
            if i != r && *f.numer() != 0 {
                row.iter_mut().zip(&pr).for_each(|(v, &p)| *v -= f * p);
            }
        }
        pivot_row[j] = Some(r);
        r += 1;
    }

    // The target is pinned down if its row has no other unknowns left in it.
    let row = &m[pivot_row[col]?];
    if row[..n]
        .iter()
        .enumerate()
        .any(|(j, v)| j != col && *v.numer() != 0)
    {
        return None;
    }
    let (x, y) = (row[n], row[n + 1]);
    (x.is_integer() && y.is_integer()).then(|| (x.to_integer() as i64, y.to_integer() as i64))
}

fn find(input: &str, target: &str) -> String {
    let mut pos = process(input);
    let mut hm = HashMap::new();
    loop {
        let mut next = Vec::new();
        let plen = pos.len();
        for (id, inst) in pos {
            match inst {
                Position::At(p) => {
                    hm.insert(id, p);
                }
                Position::Between(a, b) => {
                    if let Some(ans) = check_between(&id, &a, &b, &hm) {
                        hm.insert(ans.0, ans.1);
                    } else {
                        next.push((id, Position::Between(a, b)));
                    }
                }
                Position::From(a, p) => {
                    if let Some(ans) = check_from(&id, &a, &p, &hm) {
                        hm.insert(ans.0, ans.1);
                    } else {
                        next.push((id, Position::From(a, p)));
                    }
                }
            };
        }
        if let Some((x, y)) = hm.get(target) {
            return format!("{},{}", x, y);
        }
        if plen == next.len() {
            // Propagation is stuck: every remaining line has 2+ unknowns.
            // Solve what's left as simultaneous equations instead.
            // I used claude to do this as I've learnt in previous years that implementing this myself isn't fun.
            let (x, y) = solve_system(&next, &hm, target)
                .unwrap_or_else(|| panic!("{target} can't be pinned down"));
            return format!("{},{}", x, y);
        }
        pos = next;
    }
}

#[aoc(day7, part1)]
pub fn part1(input: &str) -> String {
    find(input, "SHOVEL")
}

#[aoc(day7, part2)]
pub fn part2(input: &str) -> String {
    find(input, "X")
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    const TESTLIST: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    #[test]
    fn sample1() {
        assert_eq!(part1(TESTLIST), "10185,13797");
        //assert_eq!(part2(TESTLIST), "10185,13797");
    }
}
