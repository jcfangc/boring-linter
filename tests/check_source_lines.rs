//! Exercise effective line boundaries and suppressions in both index and worktree.
pub mod cli;
use cli::Fixture;
const TYPING: &str = "type-suppressions";
const SIZE: &str = "effective-lines";
const PY: &str = "sample.py";
const RS: &str = "sample.rs";
const IGNORE: &str = "109";
const LENGTH: &str = "110";
const COUNT: &[&str] = &[cli::RULE_FLAG, LENGTH];
const ALL: &[&str] = &["."];
const PASS: &str = "pass\n";
const LINE: &str = "const _: () = (); // inline\r\n";
const LOW_COUNT: &str = "401 effective lines";
const PHYSICAL_COUNT: &str = "409 physical lines";
const DIRECTIVE_ID: u64 = 109;
const REVIEW: &str = "review";
const SPLIT: &str = "split";
const SOURCE: &str = "effective lines";
const LIMIT: usize = 400;
const LOW: usize = 401;
const HIGH: usize = 500;
const OVER: usize = 501;
const PY_CODE: usize = 7;
const COMMENTS: &str = "\u{feff}//! docs\r\n/* outer\r\n /* nested */\r\n*/\r\n\r\n";
const APPROVED: &str =
    "// boring:reason[110] Keep this single generated protocol table in wire order.\n";
#[test]
fn real_type_directives_have_independent_lines_and_index_evidence() {
    let project = Fixture::from_project(TYPING);
    project.stage(ALL);
    project.revise(PY, PASS);
    let rows = project.check_json(&[cli::RULE_FLAG, IGNORE, cli::STAGED_FLAG], cli::FINDINGS);
    const SITES: &[u64] = &[1, 2, 8];
    assert_eq!(rows.len(), SITES.len(), "{rows:?}");
    // Only lexer-confirmed directives without an adjacent explanation qualify.
    // boring:reason[26] zip supplies the diagnostic and its expected physical source line.
    for (row, line) in rows.iter().zip(SITES) {
        // Both families have one shared rule identity.
        assert_eq!(row[cli::LINE_KEY], *line);
        assert_eq!(row[cli::RULE_NUMBER_KEY], DIRECTIVE_ID);
    }
    assert!(
        project
            .check_json(&[cli::RULE_FLAG, IGNORE], cli::SUCCESS)
            .is_empty()
    );
}
#[test]
fn docstrings_are_documentation_but_sql_belongs_to_the_program() {
    let project = Fixture::from_project(SIZE);
    let header = project.read(PY);
    project.revise(PY, format!("{header}{}", PASS.repeat(LIMIT - PY_CODE)));
    project.stage(ALL);
    assert!(project.check_json(COUNT, cli::SUCCESS).is_empty());
    project.revise(PY, format!("{header}{}pass", PASS.repeat(LIMIT - PY_CODE)));
    let rows = project.check_json(COUNT, cli::FINDINGS);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(
        rows[0][cli::CAUSE_KEY]
            .as_str()
            .unwrap()
            .contains(LOW_COUNT)
    );
    assert!(
        rows[0][cli::CAUSE_KEY]
            .as_str()
            .unwrap()
            .contains(PHYSICAL_COUNT)
    );
}
#[test]
fn one_highest_tier_per_file_uses_the_selected_blob() {
    let project = Fixture::empty(SIZE);
    project.create(RS, format!("{COMMENTS}{}", LINE.repeat(OVER)));
    project.stage(ALL);
    // A lower worktree count must never hide the higher tier already in the index.
    for count in [LIMIT, LOW, HIGH, OVER] {
        // Keep the terminator off the last statement to exercise physical line semantics.
        project.revise(RS, format!("{COMMENTS}{}", LINE.repeat(count).trim_end()));
        let rows = project.check_json(COUNT, i32::from(count > LIMIT));
        assert_eq!(rows.len(), usize::from(count > LIMIT));
        // Report the exact count and the highest applicable remedy only.
        // boring:reason[25] Tier evidence exists only above the lower inclusive limit.
        if let Some(row) = rows.first() {
            // A separate row at 401 would make the total ambiguous.
            assert!(
                row[cli::CAUSE_KEY]
                    .as_str()
                    .unwrap()
                    .contains(&format!("{count} {SOURCE}"))
            );
            assert_eq!(
                row[cli::REMEDY_KEY].as_str().unwrap().contains(SPLIT),
                count > HIGH
            );
            assert_eq!(row[cli::SEVERITY_KEY], REVIEW);
        }
    }
    project.revise(RS, format!("{APPROVED}{}", LINE.repeat(OVER)));
    assert!(project.check_json(COUNT, cli::SUCCESS).is_empty());
    let rows = project.check_json(&[cli::RULE_FLAG, LENGTH, cli::STAGED_FLAG], cli::FINDINGS);
    assert_eq!(rows.len(), 1);
    assert!(rows[0][cli::REMEDY_KEY].as_str().unwrap().contains(SPLIT));
}

const WHY: &str = "One reviewed checker boundary in the selected type stub.";
const EXEMPTED: &str = "exempt";
#[test]
fn file_explanations_survive_cli_round_trips_and_stay_scoped() {
    let project = Fixture::from_project(TYPING);
    project.stage(ALL);
    let before = project.check_json(&[cli::RULE_FLAG, IGNORE], cli::FINDINGS);
    assert!(!before.is_empty());
    let output = project.run(
        cli::EXEMPT,
        &[IGNORE, cli::FILE_FLAG, PY, cli::REASON_FLAG, WHY],
    );
    assert!(output.status.success(), "{output:?}");
    let rows = project.check_json(&[cli::RULE_FLAG, IGNORE], cli::SUCCESS);
    assert_eq!(rows.len(), before.len());
    assert!(rows.iter().all(|f| f[cli::SEVERITY_KEY] == EXEMPTED));
    // The lock has not yet been staged, so the original index remains unapproved.
    assert_eq!(
        project
            .check_json(&[cli::RULE_FLAG, IGNORE, cli::STAGED_FLAG], cli::FINDINGS)
            .len(),
        before.len()
    );
}
