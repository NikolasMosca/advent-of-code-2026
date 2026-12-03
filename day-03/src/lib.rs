use std::collections::HashSet;
use std::fmt::Display;

type Position = (usize, usize);
type Square = [Position; 4];
type SignedPosition = (i64, i64);
type SignedSquare = [SignedPosition; 4];

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Tree,
    Ground,
}

fn parse_grid(input: &str) -> Vec<Vec<Cell>> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Cell::Tree,
                    '.' => Cell::Ground,
                    other => panic!("invalid map character: {other:?}"),
                })
                .collect()
        })
        .collect()
}

fn find_trees(grid: &[Vec<Cell>]) -> HashSet<Position> {
    let mut trees = HashSet::new();
    for (row, cells) in grid.iter().enumerate() {
        for (col, cell) in cells.iter().enumerate() {
            if *cell == Cell::Tree {
                trees.insert((row, col));
            }
        }
    }
    trees
}

fn check_is_square(trees: &HashSet<Position>, from: Position) -> Vec<Square> {
    let (row, col) = from;
    let mut squares = Vec::new();

    for &(other_row, other_col) in trees {
        if other_row != row || other_col == col {
            continue;
        }
        let side = col.abs_diff(other_col);

        let mut candidate_rows = vec![row + side];
        if row >= side {
            candidate_rows.push(row - side);
        }

        for r in candidate_rows {
            if trees.contains(&(r, col)) && trees.contains(&(r, other_col)) {
                let mut square = [(row, col), (row, other_col), (r, col), (r, other_col)];
                square.sort();
                squares.push(square);
            }
        }
    }

    squares
}

fn check_is_square_any_rotation(trees: &HashSet<SignedPosition>, from: SignedPosition) -> Vec<SignedSquare> {
    let (row, col) = from;
    let mut squares = Vec::new();

    for &(other_row, other_col) in trees {
        if (other_row, other_col) == from {
            continue;
        }
        let (delta_row, delta_col) = (other_row - row, other_col - col);

        // Rotate the edge vector by 90 degrees: (dr, dc) -> (-dc, dr).
        let third = (other_row - delta_col, other_col + delta_row);
        let fourth = (row - delta_col, col + delta_row);

        if trees.contains(&third) && trees.contains(&fourth) {
            let mut square = [from, (other_row, other_col), third, fourth];
            square.sort();
            squares.push(square);
        }
    }

    squares
}

pub fn part1(input: &str) -> impl Display {
    let grid = parse_grid(input);
    let trees = find_trees(&grid);
    let mut found: HashSet<Square> = HashSet::new();

    for &tree in &trees {
        for square in check_is_square(&trees, tree) {
            found.insert(square);
        }
    }

    found.len()
}

pub fn part2(input: &str) -> impl Display {
    let grid = parse_grid(input);
    let trees: HashSet<SignedPosition> = find_trees(&grid)
        .into_iter()
        .map(|(row, col)| (row as i64, col as i64))
        .collect();
    let mut found: HashSet<SignedSquare> = HashSet::new();

    for &tree in &trees {
        found.extend(check_is_square_any_rotation(&trees, tree));
    }

    found.len()
}
