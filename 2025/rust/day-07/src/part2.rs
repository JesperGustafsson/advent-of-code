use std::collections::HashMap;

use itertools::Itertools;

const MAX_ITERATIONS: usize = 50;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut splits = 0;
    let tree = input.lines().collect_vec();

    let start_position =
        tree[0].chars().position(|c| c == 'S').unwrap();

    let mut positions = vec![(start_position)];

    let mut hashthing = HashMap::<usize, usize>::default();
    hashthing.insert(start_position, 1);

    for (indx, line) in tree.iter().enumerate() {
        println!("{} ({})", line, indx);
        for position in hashthing.clone().keys() {
            let char =
                line.chars().collect_vec()[*position];
            match char {
                '^' => {
                    let count_at_position = hashthing
                        .get(position)
                        .unwrap()
                        .to_owned();
                    let left_position = position - 1;
                    let right_position = position + 1;
                    hashthing
                        .entry(left_position)
                        .and_modify(|v| {
                            *v += count_at_position
                        })
                        .or_insert(count_at_position);
                    hashthing
                        .entry(right_position)
                        .and_modify(|v| {
                            *v += count_at_position
                        })
                        .or_insert(count_at_position);
                    hashthing.remove(position);
                    println!("");
                }
                // _ => positions.push(position),
                _ => (),
            }
        }
    }
    let sum = hashthing.values().sum::<usize>();

    println!("sum: {}", sum);
    println!("hashting: {:?}", hashthing);
    Ok(sum.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";
        assert_eq!("40", process(input)?);
        Ok(())
    }

    #[test]
    fn test_sub_process_1() -> miette::Result<()> {
        let input = ".......S.......
...............
.......^.......
...............";
        assert_eq!("2", process(input)?);
        Ok(())
    }

    #[test]
    fn test_sub_process_2() -> miette::Result<()> {
        let input = ".......S.......
...............
.......^.......
...............
......^.^......
...............";
        assert_eq!("4", process(input)?);
        Ok(())
    }

    #[test]
    fn test_sub_process_3() -> miette::Result<()> {
        let input = ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............";
        assert_eq!("8", process(input)?);
        Ok(())
    }

    #[test]
    fn test_sub_process_0() -> miette::Result<()> {
        let input = ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";
        assert_eq!("40", process(input)?);
        Ok(())
    }
}
