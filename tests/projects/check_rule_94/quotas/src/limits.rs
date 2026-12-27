fn capped(amount: u32) -> u32 {
    amount.min(100)
}

pub struct DayQuota(pub u32);
pub struct NightQuota(pub u32);

impl DayQuota {
    pub fn remaining(&self) -> u32 {
        capped(self.0)
    }
}

impl NightQuota {
    pub fn remaining(&self) -> u32 {
        capped(self.0 / 2)
    }
}

#[cfg(test)]
mod tests_for_capped;

#[cfg(test)]
mod tests_for_day_quota_remaining {
    #[test]
    fn applies_the_daily_cap() {
        assert_eq!(super::DayQuota(120).remaining(), 100);
    }
}

#[cfg(test)]
mod tests_for_night_quota_remaining {
    #[test]
    fn halves_before_capping() {
        assert_eq!(super::NightQuota(120).remaining(), 60);
    }
}
