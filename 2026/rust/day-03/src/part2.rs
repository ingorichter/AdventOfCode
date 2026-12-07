use std::collections::HashSet;
use aoc_common::point::Point2D;
use itertools::Itertools;
use crate::input_parser::parse_input;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let tree_set: HashSet<Point2D> = parse_input(input);

    let allow_rotation = true;

    let result = tree_set.iter()
        .array_combinations()
        .filter(|[a, b]| allow_rotation || a.x == b.x || a.y == b.y)
        .map(|[a, b]| {
            let d = *b - *a;
            let perp = Point2D::new(-d.y, d.x);
            let side1 = tree_set.contains(&(*a + perp)) && tree_set.contains(&(*b + perp));
            let side2 = tree_set.contains(&(*a - perp)) && tree_set.contains(&(*b - perp));
            side1 as usize + side2 as usize
        })
        .sum::<usize>()
        / 4;
    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    use super::*;

    #[rstest]
    #[case("#...#
.....
.....
.....
#...#", "1")]
    #[case(".#...
....#
.....
#....
...#.", "1")]
    #[case("..#..
.....
#...#
.....
..#..", "1")]
    #[case("....#..
.......
#......
.......
......#
.......
..#....", "1")]
    #[case("#..#
.##.
.##.
#..#", "2")]
    #[case("#..#..#
.......
.......
#..#..#
.......
.......
#..#..#", "6")]
    #[case("..#....
....#..
.#....#
...#...
#....#.
..#....
....#..", "6")]
    #[case("#.###
.##.#
##.##
.#.#.
.##.#", "5")]
    #[case("#######
#######
#######
#######
#######
#######
#######", "196")]
    fn test_process(#[case] input: &str, #[case] expected: &str) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
