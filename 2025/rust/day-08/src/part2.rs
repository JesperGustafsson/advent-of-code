use std::collections::HashMap;

use itertools::{Itertools, Tuples};

type X = i64;
type Y = i64;
type Z = i64;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let positions = input
        .lines()
        .map(|b| {
            let positions = b.split(",").collect_vec();

            (
                positions[0].parse::<X>().unwrap(),
                positions[1].parse::<Y>().unwrap(),
                positions[2].parse::<Z>().unwrap(),
            )
        })
        .collect_vec();

    // println!("positions {:?}", positions);

    let mut circuits: Vec<Vec<(X, Y, Z)>> = vec![];

    let mut last_connection =
        (&positions[0], &positions[1], 0);

    for (indx, testa) in positions
        .iter()
        .tuple_combinations()
        .map(|(a, b)| {
            // println!("{:?}{:?}", a, b);
            // let test = a.0 - b.0.abs().pow(2);

            let distance = (a.0 - b.0).abs().pow(2)
                + (a.1 - b.1).abs().pow(2)
                + (a.2 - b.2).abs().pow(2);

            (a, b, distance)
        })
        .sorted_by(|a, b| a.2.cmp(&b.2))
        .enumerate()
    {
        let matching_circuits = circuits
            .iter_mut()
            .positions(|c| {
                c.contains(testa.0) || c.contains(testa.1)
            })
            .collect_vec();

        println!(
            "indx {}:  {:?}",
            indx, &matching_circuits
        );

        match matching_circuits.as_slice() {
            [] => circuits.push(vec![*testa.0, *testa.1]),
            [index] => {
                let contains_a =
                    circuits[*index].contains(testa.0);
                let contains_b =
                    circuits[*index].contains(testa.1);

                match (contains_a, contains_b) {
                    (false, true) => {
                        println!("contains b");
                        circuits[*index].push(*testa.0);
                    }
                    (true, false) => {
                        println!("contains a");
                        circuits[*index].push(*testa.1);
                    }
                    _ => (),
                }
            }
            [index_a, index_b] => {
                let mut other = circuits[*index_b].clone();
                circuits[*index_a].append(&mut other);
                circuits.remove(*index_b);
            }
            _ => unreachable!(),
        }
        if circuits[0].len() == positions.len() {
            last_connection = testa;
            break;
        }
    }
    let sum = last_connection.0.0 * last_connection.1.0;
    println!("circuits: {:?}", circuits);
    println!("sum: {}", sum);
    Ok(sum.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_processa() -> miette::Result<()> {
        let input = "162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689";
        assert_eq!("25272", process(input)?);
        Ok(())
    }
}
