use itertools::Itertools;

#[tracing::instrument]
pub fn process(_input: &str) -> miette::Result<String> {
    let positions = _input
        .lines()
        .map(|l| {
            let split: (&str, &str) =
                l.split(",").collect_tuple().unwrap();

            (
                split.0.parse::<i64>().unwrap(),
                split.1.parse::<i64>().unwrap(),
            )
        })
        .collect_vec();
    for (a, b) in positions.iter().tuple_combinations() {}

    let test = positions
        .iter()
        .tuple_combinations::<(&(i64, i64), &(i64, i64))>()
        .fold(0, |a, c| {
            let a_height = c.0.0 - c.1.0 + 1;
            let a_width = c.0.1 - c.1.1 + 1;
            let a_size = a_height * a_width;
            a_size.max(a)
        });
    Ok(test.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3";
        assert_eq!("40", process(input)?);
        Ok(())
    }
}
