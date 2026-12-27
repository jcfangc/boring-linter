use proptest::prelude::*;

proptest! {
    #[test]
    fn rounds_down(seconds in 0u32..86_400) {
        let rounded = super::whole_minutes(seconds) * 60;
        prop_assert!(rounded <= seconds && seconds - rounded < 60);
    }
}
