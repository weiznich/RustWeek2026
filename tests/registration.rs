use diesel::prelude::*;
use diesel::ExpressionMethods;
use race_timing::database::schema::{competitions, participants, races};
use race_timing::database::Id;

#[tokio::test]
async fn check_registration() {
    let (_router, state) = race_timing::setup(super::test_config(true)).await;

    // setup the test case
    // we need to do some cleanup of the test data here
    let (participant_count, _competition_id, km11_id) = state
        .with_connection(|conn| {
            diesel::delete(participants::table).execute(conn)?;
            let km11_id = races::table
                .filter(races::name.eq("11km"))
                .select(races::id)
                .get_result::<Id>(conn)?;
            let count = participants::table.count().get_result::<i64>(conn)?;
            let competition_id = competitions::table
                .select(competitions::id)
                .first::<Id>(conn)?;
            Ok((count, competition_id, km11_id))
        })
        .await
        .unwrap();

    assert_eq!(participant_count, 0);

    let value = serde_json::json! {{
        "lastname": "Doe",
        "firstname": "John",
        "age": 1996,
        "male": true,
        "club": "RustWeek Running Club",
        "race": km11_id.to_string(),
        "consent": "on",
    }};
    let _body = serde_urlencoded::to_string(&value).unwrap();
    // Here we need to perform the actual test work
    //
    // For that we need to perform the following steps:
    // 1. Send the request via axum's oneshot api
    // 2. Verify that we get back a response indicating that the
    //    operation was sucessfull
    // 3. Use the provided state to verify that
    //    the data are inserted in the database as expected
    panic!("Do the actual test work");
}

// Bonus task
// Write a similar test that verifies that we cannot
// create invalid data (e.g. not checking consent or mismatch in age/race)
