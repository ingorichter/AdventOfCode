use aoc_common::common::make_grid;
use aoc_common::point::Point2D;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let paper_roll_grid = make_grid(input);
    // info!("Paper roll grid: {:?}", paper_roll_grid);

    // 1. iterate over each cell in the grid
    // 2. for each cell, find all connected neighbors with the same value
    // 3. if the number of connected neighbors is less than 4, count it
    // I need the sum of all cells that have less than 4 connected neighbors with the same value
    let prolls = paper_roll_grid.indexed_iter().filter(|(point, value)| {
        // info!("Cell at {:?} has value {}", point, value);
        if **value == '@' {
            let neighbors: Vec<(usize, usize)> = paper_roll_grid.neighbors8(*point).filter(|neighbor_point| {
                paper_roll_grid.get(&Point2D::from_tuple(*neighbor_point)).copied() == Some('@')
            }).collect();

            // info!("Cell at {:?} has neighbors: {:?}", point, neighbors);
            neighbors.len() < 4
        } else { false }
    }).count();

    // info!("Paper rolls with less than 4 neighbors: {:?}", prolls);

    Ok(prolls.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_log::test]
    fn test_process() -> miette::Result<()> {
        let input = "..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.";
        assert_eq!("13", process(input)?);
        Ok(())
    }
}
