use std::collections::HashSet;

#[derive(Debug)]
enum Button {
    Val(i64),
    Mult(i64),
    Div(i64),
    Oct(),
    Swap(i64, i64),
}
fn process(input: &str) -> Vec<Button> {
    let mut v = Vec::new();
    for l in input.split_ascii_whitespace() {
        let l = &l[1..l.len() - 1];
        let b = match l.chars().nth(0).unwrap() {
            'o' => Button::Oct(),
            'b' => Button::Div(10),
            '/' => Button::Div(l[1..].parse::<i64>().unwrap()),
            '*' => Button::Mult(l[1..].parse::<i64>().unwrap()),
            _ => {
                let d1 = l.chars().nth(0).unwrap().to_digit(10).unwrap() as i64;
                if l.len() > 1 {
                    let d2 = l.chars().nth(3).unwrap().to_digit(10).unwrap() as i64;
                    Button::Swap(d1, d2)
                } else {
                    Button::Val(d1)
                }
            }
        };
        v.push(b);
    }
    v
}

fn swap(init: i64, a: i64, b: i64) -> i64 {
    let mut c = init.to_string();
    c = c.replace(&a.to_string(), &b.to_string());
    c.parse().unwrap()
}

fn oct(mut init: i64) -> i64 {
    let mut v = 0;
    let mut mult = 1;
    while init > 0 {
        v += (init % 8) * mult;
        mult *= 10;
        init /= 8;
    }
    v
}

fn extend(buttons: &Vec<Button>, start: &HashSet<i64>) -> HashSet<i64> {
    let mut next = HashSet::new();
    for init in start.iter() {
        for b in buttons.iter() {
            let new = match b {
                Button::Val(d) => (init * 10) + d,
                Button::Mult(d) => init * d,
                Button::Div(d) => init / d,
                Button::Swap(x, y) => swap(*init, *x, *y),
                Button::Oct() => oct(*init),
            };
            if new <= 9999 && start.contains(&new) == false {
                next.insert(new);
            }
        }
    }
    next
}

#[aoc(day5, part1)]
pub fn part1(input: &str) -> i64 {
    let v = process(input);
    let mut hm = HashSet::new();
    hm.insert(0);
    for _ in 0..3 {
        let next = extend(&v, &hm);
        hm.extend(next.into_iter());
    }
    hm.iter().sum::<i64>()
}

#[aoc(day5, part2)]
pub fn part2(input: &str) -> i64 {
    let v = process(input);
    let mut hm = HashSet::new();
    hm.insert(0);
    for _ in 0.. {
        let next = extend(&v, &hm);
        if next.len() == 0 {
            break;
        }
        hm.extend(next.into_iter());
    }
    hm.iter().sum::<i64>()
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    const TESTLIST: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    #[test]
    fn sample1() {
        assert_eq!(part1(TESTLIST), 4268);
        assert_eq!(part2(TESTLIST), 35332647);
    }
}
