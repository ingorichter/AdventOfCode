use std::collections::HashMap;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let order = "rvbgyo";
    let mut waypoints = "roygbv".chars().cycle();

    let mut v: Vec<char> = input.trim_suffix("\n").chars().collect();
    v.sort_by_key(|c| order.find(*c).unwrap_or(usize::MAX));
    let _current_waypoint = waypoints.next().unwrap(); // advance position by 1
    let mut steps = 0;
    for next_waypoint in v {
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
    #[case("vrvbvg", "33")]
    #[case("rybryb", "32")]
    #[case("rrbbyy", "32")]
    #[case("groovyyoyo", "55")]
    #[case("roygbvroygbvroygbv", "103")]
    fn test_process(#[case] input: &str, #[case] expected: &str) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);

        Ok(())
    }
}
