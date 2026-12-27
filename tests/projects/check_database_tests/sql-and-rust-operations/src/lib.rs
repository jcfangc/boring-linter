pub const FIND: &str = include_str!("databases/query/apples/find.SQL");
pub const RESTOCK: &str = include_str!("../databases/mutation/apples/restock.sql");

pub mod databases {
    pub mod mutation {
        pub mod apples {
            pub mod buy;
        }
    }
}
