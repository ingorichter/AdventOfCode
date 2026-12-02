use itertools::Itertools;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut ids = Vec::new();
    input.lines().for_each(|line| {
        ids.push(line.parse::<i32>().unwrap());
    });

    let top3: Vec<_> = ids.iter().counts().into_iter().sorted_by(|a, b| b.1.cmp(&a.1)).take(3).collect();
    let result = top3.iter().map(|(v, _)| **v).product::<i32>();
    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_DATA_PART1: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_process() -> miette::Result<()> {
        assert_eq!("186276", process(TEST_DATA_PART1)?);
        Ok(())
    }
}
