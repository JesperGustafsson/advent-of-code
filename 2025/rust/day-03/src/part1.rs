use itertools::Itertools;

#[tracing::instrument]
pub fn process(_input: &str) -> miette::Result<String> {
    let lines = _input.lines();
    let mut total = 0;
    for line in lines {
        total += process_line(line);
    }
    Ok(total.to_string())
}

pub fn process_line(line: &str) -> i32 {
    let highest_digits: Vec<char> =
        line.chars().k_largest(2).collect();

    let highest_digit = highest_digits[0];
    let second_highest_digit = highest_digits[1];

    let first_instance_of_highest_digit =
        line.find(highest_digit).unwrap();

    let mut combined = format!(
        "{}{}",
        second_highest_digit, highest_digit
    );
    if first_instance_of_highest_digit < line.len() - 1 {
        let sub_string =
            &line[first_instance_of_highest_digit + 1..];

        let highest_digits: Vec<char> =
            sub_string.chars().k_largest(1).collect();

        let second_highest_digit = highest_digits[0];
        combined = format!(
            "{}{}",
            highest_digit, second_highest_digit
        );
    };

    combined.parse::<i32>().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "987654321111111
811111111111119
234234234234278
818181911112111";
        assert_eq!("357", process(input)?);
        Ok(())
    }
    #[test]
    fn test_987654321111111() {
        assert_eq!(98, process_line("987654321111111"));
    }

    #[test]
    fn test_811111111111119() {
        assert_eq!(89, process_line("811111111111119"));
    }

    #[test]
    fn test_234234234234278() {
        assert_eq!(78, process_line("234234234234278"));
    }
    #[test]
    fn test_818181911112111() {
        assert_eq!(92, process_line("818181911112111"));
    }
}
