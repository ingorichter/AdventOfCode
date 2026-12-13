use std::collections::{HashSet, VecDeque};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut funcs: Vec<Box<dyn Fn(u32) -> u32>> = Vec::new();

    for token in input.split_whitespace() {
        if token == "[bksp]" {
            funcs.push(Box::new(|x| x / 10));
        } else if token == "[oct]" {
            funcs.push(Box::new(|x| format!("{x:o}").parse().unwrap()));
        } else if let Some((from, to)) = token
            .strip_prefix('[')
            .and_then(|t| t.strip_suffix(']'))
            .and_then(|t| t.split_once("->"))
        {
            let (from, to) = (from.to_string(), to.to_string());
            funcs.push(Box::new(move |x| {
                x.to_string().replace(&from, &to).parse().unwrap()
            }));
        } else if let Some(divisor) = token.strip_prefix("[/").and_then(|x| x.strip_suffix("]")) {
            funcs.push(Box::new(|x| x / (divisor.parse::<u32>().unwrap())))
        } else if let Some(factor) = token.strip_prefix("[*").and_then(|x| x.strip_suffix("]")) {
            funcs.push(Box::new(|x| { x * factor.parse::<u32>().unwrap() }))
        } else if let Some(digit) = token.strip_prefix("[").and_then(|x| x.strip_suffix("]")) {
            funcs.push(Box::new(|x| x * 10 + (digit.parse::<u32>().unwrap())));
        }
    }

    // BFS
    let mut queue: VecDeque<u32> = VecDeque::from([0]);
    let mut seen = HashSet::new();

    while !queue.is_empty() {
        let total = queue.pop_front().unwrap();
        if !seen.contains(&total) {
            seen.insert(total);

            funcs.iter().for_each(|func| {
                let new_value = func(total);
                if new_value < 10000 {
                    queue.push_back(new_value);
                }
            });
        }
    }

    let result = seen.iter().sum::<u32>();

    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case::hello_world("[9] [*9] [/2] [1->9] [oct] [bksp]", "35332647")]
    fn test_process(#[case] input: &str, #[case] expected: &str) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
