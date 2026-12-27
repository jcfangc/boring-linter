use super::test_support_for_check_intent_comments::verify;

const SOURCE: &str = "def run():\n    try:\n        go()\n    except ValueError:\n        repair()\n    else:\n        keep()\n    finally:\n        close()";
const EXPECTED: &[usize] = &[3, 5, 7, 9];

#[test]
fn every_exception_path_requires_intent() {
    verify(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn exception_groups_keep_their_own_comments(word in "item_[a-z]{1,9}") {
        let source = format!("def run():\n    try:\n        # attempt {word}\n        go()\n    except* ValueError:\n        repair()");
        verify(&source, &[6]);
    }
}
