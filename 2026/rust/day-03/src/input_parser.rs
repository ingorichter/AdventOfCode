use std::collections::HashSet;
use aoc_common::point::Point2D;

pub fn parse_input(input: &str) -> HashSet<Point2D> {
    let mut tree_set: HashSet<Point2D> = HashSet::new();
    for (y, line) in input.lines().enumerate() {
        for (x, ch) in line.chars().enumerate() {
            if ch == '#' { tree_set.insert(Point2D::from_tuple((x, y))); }
        }
    }

    tree_set
}
