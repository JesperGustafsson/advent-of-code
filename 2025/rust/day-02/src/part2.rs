use itertools::Itertools;
use regex::Regex;

#[tracing::instrument]
pub fn process(_input: &str) -> miette::Result<String> {
    let ranges = _input.split(",");

    let mut sum = 0;

    for range in ranges {
        let range = range.split("-").collect_vec();
        let range_start = range[0].parse::<i64>().unwrap();
        let range_end = range[1].parse::<i64>().unwrap();

        for id in range_start..=range_end {
            sum += test_id(&id.to_string());
        }
    }

    Ok(sum.to_string())
}

pub fn test_id_regex(id: &str) -> i64 {
    // let mut results = vec![];

    for i in 1..=(id.len() / 2) {
        let pattern = id.split_at(i).0;

        if pattern.chars().nth(pattern.len() - 1)
            != id.chars().nth(id.len() - 1)
        {
            continue;
        }
        let re = Regex::new(pattern).unwrap();
        let matches: Vec<&str> =
            re.find_iter(id).map(|c| c.as_str()).collect();

        let exepected_nbr_of_matches =
            id.len() / pattern.len();

        if !id.len().is_multiple_of(pattern.len()) {
            continue;
        }

        if matches.len() == exepected_nbr_of_matches {
            println!("{}", id);
            return id.parse::<i64>().unwrap();
        }
    }

    0
}

pub fn get_divisors(id: &str) -> Vec<(usize, usize)> {
    match id.len() {
        1 => vec![],
        2 => vec![(1, 2)],
        3 => vec![(1, 3)],
        4 => vec![(1, 4), (2, 2)],
        5 => vec![(1, 5)],
        6 => vec![(1, 6), (2, 3), (3, 2)],
        7 => vec![(1, 7)],
        8 => vec![(1, 8), (2, 4), (4, 2)],
        9 => vec![(1, 9), (3, 3)],
        10 => vec![(1, 10), (2, 5), (5, 2)],
        _ => unreachable!(),
    }
}
pub fn test_id(id: &str) -> i64 {
    let possible_pattern_lengths = get_divisors(id);

    for (pattern_length, nbr_of_matches) in
        possible_pattern_lengths
    {
        let pattern = id.split_at(pattern_length).0;

        if pattern.chars().nth(pattern.len() - 1)
            != id.chars().nth(id.len() - 1)
        {
            continue;
        }

        let matches: Vec<(usize, &str)> =
            id.match_indices(pattern).collect();

        if matches.len() == nbr_of_matches {
            return id.parse::<i64>().unwrap();
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";
        assert_eq!("4174379265", process(input)?);
        Ok(())
    }

    #[test]
    fn test_actual() -> miette::Result<()> {
        let input = "385350926-385403705,48047-60838,6328350434-6328506208,638913-698668,850292-870981,656-1074,742552-796850,4457-6851,138-206,4644076-4851885,3298025-3353031,8594410816-8594543341,396-498,1558-2274,888446-916096,12101205-12154422,2323146444-2323289192,37-57,101-137,46550018-46679958,79-96,317592-341913,495310-629360,33246-46690,14711-22848,1-17,2850-4167,3723700171-3723785996,190169-242137,272559-298768,275-365,7697-11193,61-78,75373-110112,425397-451337,9796507-9899607,991845-1013464,77531934-77616074";
        assert_eq!("31578210022", process(input)?);
        Ok(())
    }

    #[test]
    fn test_1188511885() {
        assert_eq!(1188511885, test_id("1188511885"));
    }
    #[test]
    fn test_222222() {
        assert_eq!(222222, test_id("222222"));
    }
    #[test]
    fn test_446446() {
        assert_eq!(446446, test_id("446446"));
    }
    #[test]
    fn test_38593859() {
        assert_eq!(38593859, test_id("38593859"));
    }
    #[test]
    fn test_565656() {
        assert_eq!(565656, test_id("565656"));
    }
    #[test]
    fn test_824824824() {
        assert_eq!(824824824, test_id("824824824"));
    }
    #[test]
    fn test_2121212121() {
        assert_eq!(2121212121, test_id("2121212121"));
    }

    #[test]
    fn test_11() {
        assert_eq!(11, test_id("11"));
    }

    #[test]
    fn test_22() {
        assert_eq!(22, test_id("22"));
    }

    #[test]
    fn test_999() {
        assert_eq!(999, test_id("999"));
    }

    #[test]
    fn test_1010() {
        assert_eq!(1010, test_id("1010"));
    }
    #[test]
    fn test_1188511880() {
        assert_eq!(0, test_id("1188511880"));
    }
    #[test]
    fn test_77577777() {
        assert_eq!(0, test_id("77577777"));
    }
}
