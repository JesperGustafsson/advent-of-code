use itertools::Itertools;

#[tracing::instrument]
pub fn process(_input: &str) -> miette::Result<String> {
    let ranges = _input.split(",");

    let mut sum = 0;

    for range in ranges {
        let range = range.split("-").collect_vec();
        let range_start = range[0].parse::<i64>().unwrap();
        let range_end = range[1].parse::<i64>().unwrap();

        for id in range_start..=range_end {
            let id_string = id.to_string();
            let mid_index = id_string.len() / 2;
            let (start, end) =
                id_string.split_at(mid_index);
            if start == end {
                sum += id;
            }
        }
    }

    Ok(sum.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";
        assert_eq!("1227775554", process(input)?);
        Ok(())
    }
}
