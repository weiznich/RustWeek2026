use std::fmt::Display;
use std::str::FromStr;

use diesel::{declare_sql_function, QueryResult, SqliteConnection};
use serde::Deserialize;
use serde::Serialize;

// Custom type implementation steps:
//
// We want to change our id type to uuid's to make the id's non-sequential
// For that we need to implement a custom type wrapper as the diesel SQLite backend
// doesn't support uuid's out of the box. We want to store uuid's as binary data
// in the database, as they are "just" 128bit numbers.
//
// For this we need to:
// 1. Add the relevant two diesel derives to the `Uuid` type (don't miss the required attribute)
// 2. Implement `FromSql` and `ToSql` for the Uuid type
// 3. Define a SQL function in the `extern "SQL" block below to
//    generate UUID's in SQL queries
// 4. Register our custom SQL function in `register_functions` below.
//    We want to use `Uuid::generate()` as implementation
// 5. Change the ID type in the super module to use the uuid type defined here
// 6. Bonus Task: Write a migration to convert between a database using integer ids
//    and UUID id's

#[derive(Debug, Clone, Copy, Eq, PartialEq, Deserialize, Hash, Serialize)]
#[serde(transparent)]
pub struct Uuid(pub uuid::Uuid);

impl Uuid {
    pub fn generate() -> Self {
        Self(uuid::Uuid::now_v7())
    }
}

impl FromStr for Uuid {
    type Err = <uuid::Uuid as FromStr>::Err;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        <uuid::Uuid as FromStr>::from_str(s).map(Self)
    }
}

impl Display for Uuid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

#[declare_sql_function]
extern "SQL" {}

pub fn register_functions(conn: &mut SqliteConnection) -> QueryResult<()> {
    // Register `Uuid::generate` as custom function
    Ok(())
}

// Enable the tests to get some intial testing
// of your implementation
#[cfg(all(test, false))]
mod tests {
    use super::*;
    use diesel::Connection;
    use diesel::IntoSql;
    use diesel::RunQueryDsl;

    #[test]
    fn test_to_sql() {
        let mut conn = SqliteConnection::establish(":memory:").unwrap();
        let uuid = Uuid::generate();
        let result = diesel::select(uuid.into_sql::<Binary>())
            .get_result::<Vec<u8>>(&mut conn)
            .unwrap();

        assert_eq!(result, uuid.0.as_bytes());
    }

    #[test]
    fn test_from_sql() {
        let mut conn = SqliteConnection::establish(":memory:").unwrap();
        let uuid = Uuid::generate();
        let result = diesel::select(uuid.0.as_bytes().into_sql::<Binary>())
            .get_result::<Uuid>(&mut conn)
            .unwrap();

        assert_eq!(result, uuid);
    }

    #[test]
    fn test_generate_uuid() {
        let mut conn = SqliteConnection::establish(":memory:").unwrap();

        register_functions(&mut conn).unwrap();

        let res = diesel::select(generate_uuid()).get_result::<Uuid>(&mut conn);
        assert!(res.is_ok());
    }
}
