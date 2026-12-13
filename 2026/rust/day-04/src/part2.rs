use itertools::Itertools;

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
    let result = min_period(input.lines().join("").as_bytes());

    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    use super::*;

    #[rstest]
    #[case("rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r", "16")]
    fn test_process(#[case] input: &str, #[case] expected: &str) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
