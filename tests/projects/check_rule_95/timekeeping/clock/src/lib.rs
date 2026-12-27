pub fn whole_minutes(seconds: u32) -> u32 {
    seconds / 60
}

pub fn remaining_seconds(seconds: u32) -> u32 {
    seconds % 60
}

pub fn elapsed(start: u32, end: u32) -> u32 {
    end.saturating_sub(start)
}

#[cfg(test)]
mod tests_for_whole_minutes;

#[cfg(test)]
mod tests_for_remaining_seconds {
    #[test]
    fn drops_whole_minutes() {
        assert_eq!(super::remaining_seconds(71), 11);
    }
}

#[cfg(test)]
mod tests_for_elapsed {
    #[test]
    fn clock_reset_does_not_wrap() {
        assert_eq!(super::elapsed(9, 4), 0);
    }

    proptest::proptest! {
        #[test]
        fn never_exceeds_end(start in 0u32..1000, end in 0u32..1000) {
            assert!(super::elapsed(start, end) <= end);
        }
    }
}
