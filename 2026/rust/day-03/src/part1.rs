use std::collections::HashSet;
use aoc_common::point::Point2D;
use itertools::Itertools;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut tree_set: HashSet<Point2D> = HashSet::new();
    for (y, line) in input.lines().enumerate() {
        for (x, ch) in line.chars().enumerate() {
            if ch == '#' { tree_set.insert(Point2D::from_tuple((x, y))); }
        }
    }

    let result = tree_set.iter()
        .array_combinations()
        .filter(|[a, b]| a.y == b.y)
        .filter(|[a, b]| {
            let delta_x = (b.x - a.x).abs();
            tree_set.contains(&Point2D { x: a.x, y: a.y - delta_x })
                && tree_set.contains(&Point2D { x: b.x, y: b.y - delta_x })
        })
        .count();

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
    #[case(".#..#
.....
.....
.#..#
.....", "1")]
    #[case(".....
.....
.##..
.##..
.....", "1")]
    #[case("#.###
.##.#
##.##
.#.#.
.##.#", "1")]
    #[case("#..#
.##.
.##.
#..#", "2")]
    fn test_process(#[case] input: &str, #[case] expected: &str) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
