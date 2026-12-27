pub mod limits;

pub trait Allowance {
    fn available(&self) -> u32;

    fn permits(&self, requested: u32) -> bool {
        requested <= self.available()
    }
}

#[cfg(test)]
mod test_support_for_permits {
    pub struct Fixed;

    impl super::Allowance for Fixed {
        fn available(&self) -> u32 {
            20
        }
    }
}

#[cfg(test)]
mod tests_for_permits {
    use super::{Allowance, test_support_for_permits::Fixed};

    #[test]
    fn accepts_the_last_unit() {
        assert!(Fixed.permits(20));
    }
}
