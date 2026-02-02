use itertools::Itertools;

#[tracing::instrument]
pub fn partial_process(
    _input: &str,
) -> miette::Result<(String, String)> {
    let lines = _input.lines().collect_vec();
    // println!("{:?}", &lines);

    let mut new_lines: Vec<String> = vec![];
    let mut line_index = 0;
    let mut sum = 0;

    let mut new_line = "".to_string();
    for (row_index, line) in lines.iter().enumerate() {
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

        for (index, (i2, mut char)) in test {
            let mut new_char = char;
            let char_is_roll = char == '@';
            if !char_is_roll {
                new_line = new_line + &new_char.to_string();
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
                new_char = 'x';
            }

            new_line = new_line + &new_char.to_string();
        }

        let empty_line = new_line
            .chars()
            .filter(|c| *c == '@')
            .collect_vec()
            .len()
            == 0;

        if empty_line {
            continue;
        }
        new_lines.push(new_line.clone());
        new_line = "".to_string();
        line_index += 1;
    }

    let new_input = new_lines.join("\n");
    Ok((sum.to_string(), new_input))
}

#[tracing::instrument]
pub fn process(_input: &str) -> miette::Result<String> {
    let mut loopa = true;
    let mut input = _input.to_string();
    let mut sum = 0;

    while loopa {
        let res = partial_process(&input).ok().unwrap();
        let next_input = res.1;

        input = next_input;
        sum += res.0.parse::<i32>().unwrap();
        if res.0 == "0" {
            break;
        }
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
        assert_eq!("43".to_string(), process(input)?);
        Ok(())
    }

    #[test]
    fn test_partial_process() -> miette::Result<()> {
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
        assert_eq!(
            (
                "13".to_string(),
                "..xx.xx@x.
x@@.@.@.@@
@@@@@.x.@@
@.@@@@..@.
x@.@@@@.@x
.@@@@@@@.@
.@.@.@.@@@
x.@@@.@@@@
.@@@@@@@@.
x.x.@@@.x."
                    .to_string()
            ),
            partial_process(input)?
        );
        Ok(())
    }

    #[test]
    fn test_partial_process_2() -> miette::Result<()> {
        let input = &"..xx.xx@x.
x@@.@.@.@@
@@@@@.x.@@
@.@@@@..@.
x@.@@@@.@x
.@@@@@@@.@
.@.@.@.@@@
x.@@@.@@@@
.@@@@@@@@.
x.x.@@@.x."
            .replace("x", ".");
        assert_eq!(
            (
                "12".to_string(),
                ".......x..
.@@.x.x.@x
x@@@@...@@
x.@@@@..x.
.@.@@@@.x.
.x@@@@@@.x
.x.@.@.@@@
..@@@.@@@@
.x@@@@@@@.
....@@@..."
                    .to_string()
            ),
            partial_process(input)?
        );
        Ok(())
    }
}
