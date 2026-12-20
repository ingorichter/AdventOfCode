use std::collections::{HashMap, VecDeque};

#[tracing::instrument]
fn calc_all_distances_from_corner(from: &str, lights: &HashMap<String, Vec<String>>) -> Vec<(String, u32)> {
    let mut queue = VecDeque::from([(from.to_string(), 0u32)]);
    let mut seen: HashMap<String, u32> = HashMap::new();

    while let Some((destination, distance)) = queue.pop_front() {
        if !seen.contains_key(&destination) {
            if let Some(neighbors) = lights.get(&destination) {
                for neighbor in neighbors {
                    queue.push_back((neighbor.clone(), distance + 1));
                }
            }
            seen.insert(destination, distance); // moves `destination`, so it goes last
        }
    }
    seen.into_iter().collect()
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut lights: HashMap<String, Vec<String>> = HashMap::new();

    input.lines().for_each(|line| {
        let (from, to) = line.split_once("-").unwrap();
        to.split(',').for_each(|dest| {
            lights.entry(dest.to_string()).or_default().push(from.to_string());
            lights.entry(from.to_string()).or_default().push(dest.to_string());
        });
    });

    // find the corners. Corners have two neighbors
    // Corners have two neighbors; the center is equidistant from all 4
    let center = lights
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2) // corners have two neighbors
        .flat_map(|(corner, _)| calc_all_distances_from_corner(corner, &lights))
        .fold(HashMap::new(), |mut counts, pair| {
            *counts.entry(pair).or_insert(0usize) += 1;
            counts
        })
        .into_iter()
        .find(|(_, count)| *count == 4)
        .map(|((node, _), _)| node)
        .expect("no node is equidistant from all 4 corners");

    Ok(center.parse().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::lightgrid("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3", "6")]
    fn test_process(#[case] input: &str, #[case] expected: &str) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
