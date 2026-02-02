use itertools::Itertools;

#[tracing::instrument]
pub fn process(_input: &str) -> miette::Result<String> {
    let mut sum = 0;
    let mut lines = _input.lines().collect_vec();

    let first_line = lines[0];

    let first_line_split =
        first_line.split_whitespace().collect_vec();

    let nbr_of_columns = first_line_split.len();

    let operators = lines
        .pop()
        .unwrap()
        .split_whitespace()
        .collect_vec();

    for col in 0..nbr_of_columns {
        let operator = operators[col];
        let col_sum = lines.iter().fold(
            match operator {
                "*" => 1,
                _ => 0,
            },
            |acc, line| {
                let line_split =
                    line.split_whitespace().collect_vec();

                let term_string = line_split[col];

                let term_parsed =
                    term_string.parse::<i64>().unwrap();

                match operator {
                    "+" => acc + term_parsed,
                    "*" => acc * term_parsed,
                    _ => unreachable!(),
                }
            },
        );

        sum += col_sum;
    }

    Ok(sum.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "123 328  51 64
45 64  387 23
6 98  215 314
*   +   *   +  ";
        assert_eq!("4277556", process(input)?);
        Ok(())
    }
}
