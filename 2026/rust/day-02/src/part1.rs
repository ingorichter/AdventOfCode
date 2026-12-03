#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut waypoints = "roygbv".chars().cycle();
    let _current_waypoint = waypoints.next().unwrap(); // advance position by 1
    let mut steps = 0;
    for next_waypoint in input.trim_suffix("\n").chars() {
        let index = waypoints.position(|waypoint| waypoint == next_waypoint).unwrap();
        steps += index + 1;
    }

    Ok(steps.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case("roygbv", "11")]
    #[case("vbgyor", "30")]
    #[case("vvvvvv", "35")]
    fn test_process(#[case] input: &str, #[case] expected: &str) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);

        Ok(())
    }
}
