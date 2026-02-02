use itertools::Itertools;

const MAX_ITERATIONS: usize = 50;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut sum = 0;
    let tree = input.lines().collect_vec();

    let start_position =
        tree[0].chars().position(|c| c == 'S').unwrap();

    let mut positions = vec![start_position];

    for line in tree {
        let mut updated_positions = vec![];
        for position in positions.clone() {
            let char = line.chars().collect_vec()[position];
            match char {
                '^' => {
                    updated_positions.push(position - 1);
                    updated_positions.push(position + 1);
                    sum += 1;
                }
                _ => updated_positions.push(position),
            }
        }

        updated_positions.sort();
        updated_positions.dedup();
        positions = updated_positions;
    }
    println!("sum: {}", sum);
    Ok(sum.to_string())
}

pub fn print_tree(tree: &Vec<&str>) {
    for line in tree {
        println!("{}", line);
    }
}

pub fn go_down(tree: Vec<&str>) -> i32 {
    println!("======================");

    println!("Current tree:");
    print_tree(&tree);

    let size = (tree.len(), tree.last().unwrap().len());

    let mut next_pos = (1, tree[0].find("S").unwrap());

    let path = tree
        .iter()
        .enumerate()
        .map(|l| {
            (
                l.0,
                l.1.chars().collect_vec()[next_pos.1],
            )
        })
        .collect_vec();

    let will_hit = path.iter().find(|c| c.1 == '^');

    // println!("Will hit:{}", will_hit.is_some());
    if will_hit.is_none() {
        return 0;
    }

    // println!("{:?},{:?}´", path, will_hit);

    let new_tree = tree[will_hit.unwrap().0 + 1..].to_vec();

    let mut new_top_left = tree[1].to_string();
    new_top_left.replace_range(
        next_pos.1 - 1..=next_pos.1 - 1,
        "S",
    );
    let mut new_tree_left = new_tree.clone();
    new_tree_left.insert(0, &new_top_left);
    // println!("New tree left:");
    // print_tree(&new_tree_left);

    let mut new_top_right = tree[1].to_string();
    new_top_right.replace_range(
        next_pos.1 + 1..=next_pos.1 + 1,
        "S",
    );
    let mut new_tree_right = new_tree.clone();
    new_tree_right.insert(0, &new_top_right);
    // println!("New tree right:");
    // print_tree(&new_tree_right);
    //
    let left = go_down(new_tree_left);
    let right = go_down(new_tree_right);

    println!("====================== HIT");
    println!("left: {}, right: {}", left, right);

    return 1 + left + right;
}

// pub fn go_down_d(input: &str) -> i32 {
//     println!("======================");

//     let tree = input.lines().collect_vec();
//     println!("Current tree:");
//     print_tree(&tree);

//     let size = (tree.len(), tree.last().unwrap().len());

//     let mut next_pos = (1, tree[0].find("S").unwrap());

//     let path = tree
//         .iter()
//         .enumerate()
//         .map(|l| {
//             (
//                 l.0,
//                 l.1.chars().collect_vec()[next_pos.1],
//             )
//         })
//         .collect_vec();

//     let will_hit = path.iter().find(|c| c.1 == '^');
//     if will_hit.is_none() {
//         return 0;
//     }

//     let mut tree_trunk =
//         tree[will_hit.unwrap().0..].to_vec();

//     let sub_top = tree_trunk[0];
//     let top =
//         sub_top.replace(".^.", "Z^Z").replace("Z^.", "Z^Z");

//     tree_trunk.remove(0);

//     let start_positions =
//         top.char_indices().filter(|c| c.1 == 'Z');

//     let mut new_tops = Vec::new();

//     for pos in start_positions {
//         let mut new_top = top.clone();
//         new_top.replace_range(pos.0..=pos.0, "S");

//         new_tops.push(new_top);
//     }

//     let new_trees = new_tops
//         .iter()
//         .map(|t| {
//             let mut new_tree = tree_trunk.clone();
//             new_tree.insert(0, t);
//             new_tree
//         })
//         .collect_vec();

//     let mut sum = 1;

//     for new_tree in new_trees {
//         let new_input = &new_tree.iter().join("\n");
//         let sub_sum = go_down(new_input);
//         sum += sub_sum;
//     }

//     return sum;
// }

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
        assert_eq!("21", process(input)?);
        Ok(())
    }
}
