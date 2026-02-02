pub fn rotate(dial: i32, rotation: &str) -> (i32, i32) {
    let (direction, rotation) = rotation.split_at(1);
    let rotation = rotation.parse::<i32>().unwrap();

    let new_dial = match direction {
        "L" => ((dial - rotation) + 1000) % 100,
        "R" => (dial + rotation) % 100,
        _ => 0,
    };

    match direction {
        "R" => {
            let distance_to_0 = 100 - dial;
            let overflowing_steps =
                rotation - distance_to_0;
            let times_at_0 = overflowing_steps / 100
                + if distance_to_0 != 0
                    && distance_to_0 <= rotation
                {
                    1
                } else {
                    0
                };

            (new_dial, times_at_0)
        }
        "L" => {
            let distance_to_0 = dial;
            let overflowing_steps =
                rotation - distance_to_0;
            let times_at_0 = overflowing_steps / 100
                + if distance_to_0 != 0
                    && distance_to_0 <= rotation
                {
                    1
                } else {
                    0
                };

            (new_dial, times_at_0)
        }
        _ => (0, 0),
    }
}

#[tracing::instrument]
pub fn process(_input: &str) -> miette::Result<String> {
    // todo!("day 01 - part 1");
    let instructions = _input.split("\n");

    let mut dial = 50;
    let mut password = 0;

    for instruction in instructions {
        let (new_dial, click_at_0) =
            rotate(dial, instruction);
        dial = new_dial;
        password += click_at_0;
    }
    Ok(password.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        // todo!("haven't built test yet");
        let input = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";
        assert_eq!("3", process(input)?);
        Ok(())
    }

    //RIGHT
    #[test]
    fn test_rotate_right_partial() -> miette::Result<()> {
        assert_eq!(rotate(50, "R22"), (72, 0));
        Ok(())
    }

    #[test]
    fn test_rotate_right_1_rotation_past()
    -> miette::Result<()> {
        assert_eq!(rotate(72, "R50"), (22, 1));
        Ok(())
    }

    #[test]
    fn test_rotate_right_1_rotation_past_perfect()
    -> miette::Result<()> {
        assert_eq!(rotate(22, "R78"), (0, 1));
        Ok(())
    }

    #[test]
    fn test_rotate_right_complete_rotation()
    -> miette::Result<()> {
        assert_eq!(rotate(0, "R100"), (0, 1));
        Ok(())
    }

    #[test]
    fn test_rotate_right_multiple_complete_rotation()
    -> miette::Result<()> {
        assert_eq!(rotate(0, "R300"), (0, 3));
        Ok(())
    }

    #[test]
    fn test_rotate_right_multiple_complete_rotation_0()
    -> miette::Result<()> {
        assert_eq!(rotate(1, "R299"), (0, 3));
        Ok(())
    }

    #[test]
    fn test_rotate_right_multiple_complete_rotation_2()
    -> miette::Result<()> {
        assert_eq!(rotate(1, "R300"), (1, 3));
        Ok(())
    }

    // LEFT
    #[test]
    fn test_rotate_left_partial() -> miette::Result<()> {
        assert_eq!(rotate(50, "L22"), (28, 0));
        Ok(())
    }

    #[test]
    fn test_rotate_left_1_rotation_past()
    -> miette::Result<()> {
        assert_eq!(rotate(28, "L50"), (78, 1));
        Ok(())
    }

    #[test]
    fn test_rotate_left_1_rotation_past_perfect()
    -> miette::Result<()> {
        assert_eq!(rotate(22, "L22"), (0, 1));
        Ok(())
    }

    #[test]
    fn test_rotate_left_complete_rotation()
    -> miette::Result<()> {
        assert_eq!(rotate(0, "L100"), (0, 1));
        Ok(())
    }

    #[test]
    fn test_rotate_left_multiple_complete_rotation()
    -> miette::Result<()> {
        assert_eq!(rotate(0, "L300"), (0, 3));
        Ok(())
    }

    #[test]
    fn test_rotate_left_multiple_complete_rotation_0()
    -> miette::Result<()> {
        assert_eq!(rotate(99, "L299"), (0, 3));
        Ok(())
    }

    #[test]
    fn test_rotate_left_multiple_complete_rotation_2()
    -> miette::Result<()> {
        assert_eq!(rotate(1, "L300"), (1, 3));
        Ok(())
    }
}
