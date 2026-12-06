use std::collections::{HashMap, HashSet};

fn adj(input: &str) -> HashMap<i64, HashSet<i64>> {
    let mut hm = HashMap::new();
    for l in input.lines() {
        let (f, a) = l.split_once("-").unwrap();
        let id = f.parse::<i64>().unwrap();

        for z in a.split(',') {
            let id_a = z.parse::<i64>().unwrap();
            let e: &mut HashSet<i64> = hm.entry(id).or_default();
            e.insert(id_a);
            let e: &mut HashSet<i64> = hm.entry(id_a).or_default();
            e.insert(id);
        }
    }
    hm
}
fn get_grid(nodes: HashMap<i64, HashSet<i64>>) -> (HashMap<(i64, i64), i64>, i64, i64) {
    let mut grid = HashMap::new();
    let mut used = HashSet::new();
    for (p, adj) in nodes.iter() {
        if adj.len() == 2 {
            let id1 = *p;
            grid.insert((0, 0), id1);
            used.insert(id1);
            break;
        }
    }

    let mut y = 0;
    loop {
        y += 1;
        let lp = *grid.get(&(0, y - 1)).unwrap();
        let mut found = false;
        for z in nodes[&lp].iter() {
            if nodes[z].len() < 4 && used.insert(*z) {
                grid.insert((0, y), *z);
                if nodes[z].len() == 2 {
                    found = true;
                }
                break;
            }
        }
        if found {
            break;
        }
    }
    let maxy = y;
    let mut x = 0;
    loop {
        x += 1;

        for y in 0..=maxy {
            let id_left = grid[&(x - 1, y)];
            for p in nodes[&id_left].iter() {
                if used.insert(*p) {
                    grid.insert((x, y), *p);

                    break;
                }
            }
        }
        if nodes[&grid[&(x, 0)]].len() == 2 {
            break;
        }
    }
    (grid, x, y)
}
#[aoc(day6, part1)]
pub fn part1(input: &str) -> i64 {
    let nodes = adj(input);
    let (grid, x, y) = get_grid(nodes);
    grid[&(x / 2, y / 2)]
}

fn rotate(grid: &HashMap<(i64, i64), i64>, x: i64, y: i64) -> HashMap<(i64, i64), i64> {
    grid.iter()
        .map(|(c, v)| ((x - c.1, c.0), *v))
        .collect::<HashMap<(i64, i64), i64>>()
}

fn flip(grid: &HashMap<(i64, i64), i64>, x: i64, y: i64) -> HashMap<(i64, i64), i64> {
    grid.iter()
        .map(|(c, v)| ((x - c.0, c.1), *v))
        .collect::<HashMap<(i64, i64), i64>>()
}

fn is_good(grid: &HashMap<(i64, i64), i64>) -> bool {
    for (p, v) in grid.iter() {
        if *v <= 3 {
            println!("{:?} {:?}", p, v);
        }
        if *v == 1 && *p != (47, 30) {
            return false;
        }
        if *v == 2 && *p != (29, 59) {
            return false;
        }
        if *v == 3 && *p != (56, 35) {
            return false;
        }
    }
    true
}

#[aoc(day6, part2)]
pub fn part2(input: &str) -> String {
    let nodes = adj(input);
    let (mut grid, x, y) = get_grid(nodes);
    for _ in 0..2 {
        for _ in 0..4 {
            if is_good(&grid) {
                for (c, v) in grid.iter() {
                    if *v == 2026 {
                        return format!("{},{}", c.0, c.1);
                    }
                }
            }
            grid = rotate(&grid, x, y);
        }
        grid = flip(&grid, x, y);
    }
    panic!()
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    const TESTLIST: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    #[test]
    fn sample1() {
        assert_eq!(part1(TESTLIST), 6);
        // assert_eq!(part2(TESTLIST), 0);
    }
}
