#[aoc(day11, part1)]
pub fn part1(input: &str) -> i64 {
    let mut acc = 2026;
    for l in input.lines() {
        let inst = l.split_ascii_whitespace().collect::<Vec<_>>();
        if inst.len() == 9 {
            let val = inst[8].parse::<i64>().unwrap();
            if inst[7] == "<" && acc >= val {
                continue;
            }
            if inst[7] == ">" && acc <= val {
                continue;
            }
        }
        if inst[2] == "acc" {
            let val = inst[4].parse::<i64>().unwrap();
            acc += val;
        } else {
            let val = inst[2].parse::<i64>().unwrap();
            acc = val - acc;
        }
    }
    acc
}

#[aoc(day11, part2)]
pub fn part2(input: &str) -> i64 {
    let mut options: Vec<(i64, i64)> = Vec::new();
    options.push((2026, 2026));
    for l in input.lines().rev() {
        let inst = l.split_ascii_whitespace().collect::<Vec<_>>();
        if inst.len() == 9 {
            let mut next = Vec::new();
            let val_cond = inst[8].parse::<i64>().unwrap();
            let val;
            let add;
            if inst[2] == "acc" {
                val = inst[4].parse::<i64>().unwrap();
                add = true;
            } else {
                val = inst[2].parse::<i64>().unwrap();
                add = false;
            }
            for p in options {
                let mut np = p;
                if add {
                    np.0 = np.0.saturating_sub(val);
                    np.1 = np.1.saturating_sub(val);
                } else {
                    np.1 = p.0.saturating_sub(val).saturating_mul(-1);
                    np.0 = p.1.saturating_sub(val).saturating_mul(-1);
                }
                if inst[7] == "<" {
                    if p.0 >= val_cond {
                        //entire range is outside cond
                        next.push(p);
                    } else if p.1 >= val_cond {
                        //partial range
                        next.push((val_cond, p.1));
                    }

                    if np.1 < val_cond {
                        next.push(np);
                    } else if np.0 < val_cond {
                        next.push((np.0, val_cond - 1));
                    }
                } else {
                    if p.1 <= val_cond {
                        next.push(p);
                    } else if p.0 <= val_cond {
                        next.push((p.0, val_cond));
                    }
                    if np.0 > val_cond {
                        next.push(np);
                    } else if np.1 > val_cond {
                        next.push((val_cond + 1, np.1));
                    }
                }
            }
            options = next;
            options.sort();
            let mut next = Vec::new();
            next.push(options[0]);
            for p in &options[1..] {
                let v = next.last_mut().unwrap();
                if v.1 + 1 == p.0 {
                    v.1 = p.1
                } else {
                    next.push(*p);
                }
            }
            options = next;
        } else {
            for p in options.iter_mut() {
                if inst[2] == "acc" {
                    let val = inst[4].parse::<i64>().unwrap();
                    p.0 = p.0.saturating_sub(val);
                    p.1 = p.1.saturating_sub(val);
                } else {
                    let val = inst[2].parse::<i64>().unwrap();
                    let np = *p;
                    p.1 = np.0.saturating_sub(val).saturating_mul(-1);
                    p.0 = np.1.saturating_sub(val).saturating_mul(-1);
                }
            }
        }
    }

    options.iter().map(|(l, h)| h - l + 1).sum()
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    const TESTLIST: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
    #[test]
    fn sample1() {
        assert_eq!(part1(TESTLIST), 3545);
        assert_eq!(part2(TESTLIST), 40);
    }
}
