fn min_period(s: &[u8]) -> usize {
    let n = s.len();
    (1..=n).find(|&p| {
        let mut seen = vec![b'?'; p];
        s.iter().enumerate().all(|(i, &c)| {
            if c == b'?' { return true; }
            let slot = &mut seen[i % p];
            if *slot == b'?' { *slot = c; true } else { *slot == c }
        })
    }).unwrap_or(1)
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut result: usize = 0;
    input.lines().for_each(|line| {
        result += min_period(line.as_bytes());
    });

    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    use super::*;

    #[rstest]
    #[case("rgbrgbrgbr", "3")]
    #[case("?rv", "2")]
    #[case("o??v???y", "5")]
    #[case("??bg?v??", "4")]
    #[case("??b?????", "1")]
    #[case("???", "1")]
    fn test_process(#[case] input: &str, #[case] expected: &str) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
