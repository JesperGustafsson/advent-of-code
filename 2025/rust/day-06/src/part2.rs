use std::num;

use itertools::Itertools;
use nom::{Input, number};
use tracing::info;

#[tracing::instrument]
pub fn process(_input: &str) -> miette::Result<String> {
    let mut sum = 0;
    let mut lines = _input.lines().collect_vec();
    let mut operator_line =
        lines.pop().unwrap().to_owned() + " ";

    let mut offset = 0;
    let mut operators: Vec<&str> = vec![];
    let mut start = 0;

    for (i, c) in operator_line.char_indices().skip(1) {
        if c != ' ' {
            operators.push(&operator_line[start..i]);
            start = i;
        }
    }

    operators.push(&operator_line[start..]);

    let coolperators = operators
        .iter()
        .map(|o| {
            let operator = &o[0..1];
            let size = o.len();
            (operator, size)
        })
        .collect_vec();

    for operation in coolperators {
        let numbers = lines
            .iter()
            .map(|l| {
                let number_string =
                    &l[offset..offset + operation.1 - 1];
                number_string
            })
            .collect_vec();

        offset += operation.1;

        let mut sub_sum = match operation.0 {
            "*" => 1,
            _ => 0,
        };

        for i in 0..operation.1 - 1 {
            let digits = numbers
                .iter()
                .map(|n| &n[i..=i])
                .collect_vec();

            let number = digits.join("");
            let parsed =
                number.trim().parse::<i64>().unwrap();

            match operation.0 {
                "*" => sub_sum *= parsed,
                _ => sub_sum += parsed,
            }
        }

        sum += sub_sum;
    }

    Ok(sum.to_string())
}

#[tracing::instrument]
pub fn parse(_input: &str) -> Vec<(Vec<i32>, &str)> {
    let mut sum = 0;
    let mut lines = _input.lines().collect_vec();
    let mut operator_line =
        lines.pop().unwrap().to_owned() + " ";

    let mut offset = 0;
    let mut operators: Vec<&str> = vec![];
    let mut start = 0;

    for (i, c) in operator_line.char_indices().skip(1) {
        if c != ' ' {
            operators.push(&operator_line[start..i]);
            start = i;
        }
    }

    operators.push(&operator_line[start..]);

    let coolperators = operators
        .iter()
        .map(|o| {
            let operator = &o[0..1];
            let size = o.len();
            (operator, size)
        })
        .collect_vec();

    println!("{:?}", coolperators);

    for operation in coolperators {
        let numbers = lines
            .iter()
            .map(|l| {
                let number_string =
                    &l[offset..offset + operation.1 - 1];
                // println!("{:?}", number_string);
                number_string
            })
            .collect_vec();

        offset += operation.1;

        // println!("numbers {:?}", numbers);
        let mut sub_sum = match operation.0 {
            "*" => 1,
            _ => 0,
        };

        for i in 0..operation.1 - 1 {
            let digits = numbers
                .iter()
                .map(|n| &n[i..=i])
                .collect_vec();

            let number = digits.join("");
            let parsed =
                number.trim().parse::<i64>().unwrap();
            println!(
                "{:?},{:?},{}",
                digits, number, parsed
            );

            match operation.0 {
                "*" => sub_sum *= parsed,
                _ => sub_sum += parsed,
            }
        }

        println!("subsum{}", sub_sum);
        sum += sub_sum;
    }

    println!("totalsum: {}", sum);

    vec![(vec![4, 431, 623], "+")]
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
        assert_eq!("3263827", process(input)?);
        Ok(())
    }

    #[test]
    fn test_parse() {
        let input = "123 328  51 64
 45 64  387 23
  6 98  215 314
*   +   *   +  ";

        // 123 328  51 64
        //  45 64  387 23
        //   6 98  215 314
        // *   +   *   +
        assert_eq!(
            vec![
                (vec![4, 431, 623], "+"),
                (vec![175, 581, 32], "*"),
                (vec![8, 248, 369], "+"),
                (vec![356, 24, 1], "*"),
            ],
            parse(input)
        );
    }
}

//11950004803933 - too low
