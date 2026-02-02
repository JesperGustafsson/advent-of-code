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

pub fn process_sub_string(
    sub_string: &str,
) -> (char, usize) {
    //818
    let highest_digits: Vec<char> =
        sub_string.chars().k_largest(1).collect();

    let highest_digit = highest_digits[0];

    let first_index_of_highest_digit =
        sub_string.find(highest_digit).unwrap();

    (
        highest_digit,
        first_index_of_highest_digit + 1,
    )
}

pub fn process_line(line: &str) -> i64 {
    let battery_length = 12;
    let mut indices_to_remove: Vec<usize> = vec![];

    let mut nbr_of_chars_left_to_remove =
        line.len() - battery_length;

    let mut start_index = 0;

    while nbr_of_chars_left_to_remove > 0
        && (nbr_of_chars_left_to_remove + start_index + 1)
            < line.len()
    {
        let range = &line[start_index
            ..nbr_of_chars_left_to_remove
                + start_index
                + 1];

        let biggest_digit =
            range.chars().k_largest(1).collect_vec()[0];
        let index = range.find(biggest_digit).unwrap();

        if index > 0 {
            nbr_of_chars_left_to_remove -= index;

            for i in 0..index {
                indices_to_remove.push(start_index + i);
            }
        }
        start_index += index + 1;
    }

    if nbr_of_chars_left_to_remove > 0 {
        let tail = &line[start_index..];
        let mut smallest_digits = tail
            .char_indices()
            .k_smallest_by(
                nbr_of_chars_left_to_remove,
                |a, b| a.1.cmp(&b.1),
            )
            .map(|c| c.0 + start_index)
            .collect_vec();
        indices_to_remove.append(smallest_digits.as_mut());
    }

    let res: String = line
        .chars()
        .enumerate()
        .filter(|(i, _)| !indices_to_remove.contains(i))
        .map(|(_, c)| c)
        .collect();

    res.parse::<i64>().unwrap()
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
        assert_eq!("3121910778619", process(input)?);
        Ok(())
    }
    #[test]
    fn test_987654321111111() {
        assert_eq!(
            987654321111,
            process_line("987654321111111")
        );
    }

    #[test]
    fn test_811111111111119() {
        assert_eq!(
            811111111119,
            process_line("811111111111119")
        );
    }

    #[test]
    fn test_811111111111191() {
        assert_eq!(
            811111111191,
            process_line("811111111111191")
        );
    }

    #[test]
    fn test_234234234234278() {
        assert_eq!(
            434234234278,
            process_line("234234234234278")
        );
    }
    #[test]
    fn test_818181911112111() {
        assert_eq!(
            888911112111,
            process_line("818181911112111")
        );
    }
}
