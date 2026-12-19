#[cfg(feature = "upgrades")]
mod tests_for_0001_init;
#[cfg(all(test, feature = "upgrades"))]
mod tests_for_0002_weight;
mod tests_for_all_migrations;
