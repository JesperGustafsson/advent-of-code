use std::ptr::null;

use itertools::Itertools;

#[tracing::instrument]
pub fn process(_input: &str) -> miette::Result<String> {
    let lines = _input.lines().collect_vec();

    let mut line_index = 0;
    let mut sum = 0;

    for line in &lines {
        let line_above = if line_index > 0 {
            lines[line_index - 1]
        } else {
            &" ".repeat(line.len())
        };
        let next_line = if line_index < lines.len() - 1 {
            lines[line_index + 1]
        } else {
            &" ".repeat(line.len())
        };

        let test = line.char_indices().enumerate();

        for (index, (i2, char)) in test {
            let char_is_roll = char == '@';
            if !char_is_roll {
                continue;
            }
            let chars2 = &line.chars().collect_vec()[(index
                .saturating_sub(1))
                ..=(index + 1).min(line.len() - 1)];
            let chars_above =
                &line_above.chars().collect_vec()[(index
                    .saturating_sub(1))
                    ..=(index + 1).min(line.len() - 1)];
            let chars_below =
                &next_line.chars().collect_vec()[(index
                    .saturating_sub(1))
                    ..=(index + 1).min(line.len() - 1)];

            let mut boxa = chars_above.iter().join("");

            boxa.push_str(&chars2.iter().join(""));
            boxa.push_str(&chars_below.iter().join(""));

            let nbr_of_rolls =
                boxa.matches("@").collect_vec().len()
                    - if char_is_roll { 1 } else { 0 };

            if nbr_of_rolls < 4 {
                sum += 1;
            }
        }

        line_index += 1;
    }

    Ok(sum.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.";
        //         let input = "123456789.
        // ABCDEFGHIJ
        // abcdefghij
        // @.@@@@..@.
        // @@.@@@@.@@
        // .@@@@@@@.@
        // .@.@.@.@@@
        // @.@@@.@@@@
        // .@@@@@@@@.
        // @.@.@@@.@.";
        assert_eq!("13".to_string(), process(input)?);
        Ok(())
    }
}
