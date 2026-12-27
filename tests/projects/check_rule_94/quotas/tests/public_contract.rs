fn daytime_balance() -> u32 {
    quotas::limits::DayQuota(15).remaining()
}

#[test]
fn a_new_quota_starts_with_its_full_balance() {
    assert_eq!(daytime_balance(), 15);
}
