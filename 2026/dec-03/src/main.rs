use std::collections::HashSet;

use aoc_utils::coord::Coord;

#[derive(Debug,Default,Clone,Hash,Eq,PartialEq)]
struct Forest {
    grid: Vec<Vec<char>>,
    trees: Vec<(usize,usize)>
}

fn main() {
    let str = aoc_utils::get_lines_str("input.txt")
        .map(|line| line.unwrap()+"\n")
        .collect::<String>();

    let mut forest = to_forest(&str);
    forest.grid.remove(forest.grid.len()-1); // issue in text parsing, too lazy to fix

    println!("p1: {}", p1(forest.clone()));
    println!("p2: {}", p2(forest));
}

fn p1(forest: Forest) -> u64 {
    let mut num_squares = 0_u64;
    for tree in forest.trees {
        for x in tree.1+1..forest.grid[tree.0].len() {
            let ch = forest.grid[tree.0][x];
            if ch == '#' {
                let dist = x - tree.1;
                if tree.0+dist < forest.grid.len() && forest.grid[tree.0+dist][tree.1] == '#' {
                    if tree.1+dist < forest.grid[tree.0+dist].len() && forest.grid[tree.0+dist][tree.1+dist] == '#' {
                        num_squares += 1;
                    }
                }
            }
        }
    }

    num_squares
}

fn p2(forest: Forest) -> u64 {
    let mut num_squares = 0_u64;
    let mut found = HashSet::<Vec<Coord>>::new();
    for i in 0..forest.trees.len() {
        let tree1 = forest.trees[i];

        for k in 0..forest.trees.len() {
            let tree2 = forest.trees[k];
            if tree1 == tree2 { continue; }

            let y_slope = tree2.0 as i32 - tree1.0 as i32;
            let x_slope = tree2.1 as i32 - tree1.1 as i32;

            let py1 = (tree2.0 as i32 + x_slope) as usize;
            let mx1 = (tree2.1 as i32 - y_slope) as usize;
            let py2 = (mx1 as i32 - x_slope) as usize;
            let mx2 = (py1 as i32 - y_slope) as usize;

            if py1 < 0 || py1 > forest.grid.len()-1 {
                continue;
            }

            if py2 < 0 || py2 > forest.grid[0].len()-1 {
                continue;
            }

            if mx1 < 0 || mx1 > forest.grid[0].len()-1 {
                continue;
            }

            if mx2 < 0 || mx2 > forest.grid.len()-1 {
                continue;
            }

            if forest.grid[py1][mx1] == '#' && forest.grid[mx2][py2] == '#' {
                let mut vec = Vec::new();
                vec.push(Coord { x: tree1.1 as i64, y: tree1.0 as i64 });
                vec.push(Coord { x: mx1 as i64, y: py1 as i64 });
                vec.push(Coord { x: tree2.1 as i64, y: tree2.0 as i64 });
                vec.push(Coord { x: py2 as i64, y: mx2 as i64 });
                vec.sort_by(|a,b| a.x.cmp(&b.x).then_with(|| a.y.cmp(&b.y)));

                if found.get(&vec).is_none() {
                    found.insert(vec);
                    num_squares += 1;
                }
            }
        }
    }

    num_squares
}

fn to_forest(str: &str) -> Forest {
    let mut trees = Vec::new();
    let mut grid = Vec::new();
    let mut start = 0;

    str.split('\n').for_each(|line| {
        let mut ch_i = 0;
        let mut t = Vec::new();
        line.chars().for_each(|ch| {
            if ch == '#' {
                trees.push((start, ch_i));
            }

            t.push(ch);
            ch_i += 1;
        });

        grid.push(t);
        start += 1;
    });

    Forest { grid, trees }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_sample1() {
        let str =
"#...#
.....
.....
.....
#...#";

        assert_eq!(p1(to_forest(str)), 1);
    }

    #[test]
    fn p1_sample2() {
        let str =
".#..#
.....
.....
.#..#
.....";

        assert_eq!(p1(to_forest(str)), 1);
    }

    #[test]
    fn p1_sample3() {
        let str =
".....
.....
.##..
.##..
.....";

        assert_eq!(p1(to_forest(str)), 1);
    }

    #[test]
    fn p1_sample4() {
        let str =
"#.###
.##.#
##.##
.#.#.
.##.#";

        assert_eq!(p1(to_forest(str)), 1);
    }

    #[test]
    fn p1_sample5() {
        let str =
"#..#
.##.
.##.
#..#";

        assert_eq!(p1(to_forest(str)), 2);
    }

    #[test]
    fn p1_sample6() {
        let str =
"#...#
.....
..#.#
.....
#.#.#";

        assert_eq!(p1(to_forest(str)), 2);
    }

    #[test]
    fn p1_sample7() {
        let str =
"#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

        assert_eq!(p1(to_forest(str)), 2);
    }

    #[test]
    fn p1_sample8() {
        let str =
".##..
.##.#
.....
#.##.
..##.";

        assert_eq!(p1(to_forest(str)), 2);
    }

    #[test]
    fn p1_sample9() {
        let str =
"#.#.#
.....
#.#.#
.....
#.#.#";

        assert_eq!(p1(to_forest(str)), 5);
    }

    #[test]
    fn p1_sample10() {
        let str =
"#####
#####
#####
#####
#####";

        assert_eq!(p1(to_forest(str)), 30);
    }

    #[test]
    fn p2_sample1() {
        let str =
"#...#
.....
.....
.....
#...#";

        assert_eq!(p2(to_forest(str)), 1);
    }

    #[test]
    fn p2_sample2() {
        let str =
".#...
....#
.....
#....
...#.";

        assert_eq!(p2(to_forest(str)), 1);
    }

    #[test]
    fn p2_sample3() {
        let str =
"..#..
.....
#...#
.....
..#..";

        assert_eq!(p2(to_forest(str)), 1);
    }

    #[test]
    fn p2_sample4() {
        let str =
"....#..
.......
#......
.......
......#
.......
..#....";

        assert_eq!(p2(to_forest(str)), 1);
    }

    #[test]
    fn p2_sample5() {
        let str =
"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

        assert_eq!(p2(to_forest(str)), 6);
    }

    #[test]
    fn p2_sample6() {
        let str =
"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

        assert_eq!(p2(to_forest(str)), 6);
    }

    #[test]
    fn p2_sample7() {
        let str =
"#.###
.##.#
##.##
.#.#.
.##.#";

        assert_eq!(p2(to_forest(str)), 5);
    }

    #[test]
    fn p2_sample8() {
        let str =
"#######
#######
#######
#######
#######
#######
#######";

        assert_eq!(p2(to_forest(str)), 196);
    }
}