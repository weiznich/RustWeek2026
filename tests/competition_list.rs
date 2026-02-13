use axum::body::Body;
use axum::http::{Request, StatusCode};
use diesel::prelude::*;
use diesel::ExpressionMethods;
use http_body_util::BodyExt;
use race_timing::database::schema::competitions;
use race_timing::database::Id;
use time::Date;
use tower::ServiceExt;

#[tokio::test]
async fn list_competitions_contains_all_competition() {
    let (router, state) = race_timing::setup(super::test_config(false)).await;

    let res = router
        .clone()
        .oneshot(Request::get("/index.html").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let content =
        String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap();
    let li_count = content.matches("<li>").count();
    assert_eq!(li_count, 0);

    let _competitions = state
        .with_connection(|conn| {
            // insert some test data here
            let date = Date::from_calendar_date(2024, time::Month::October, 9).unwrap();
            diesel::insert_into(competitions::table)
                .values([
                    (
                        competitions::name.eq("Test Competition 1"),
                        competitions::description.eq("Desc 1"),
                        competitions::date.eq(date),
                        competitions::location.eq("Somewhere 1"),
                        competitions::announcement.eq("http://example.com/1"),
                    ),
                    (
                        competitions::name.eq("Test Competition 2"),
                        competitions::description.eq("Desc 2"),
                        competitions::date.eq(date),
                        competitions::location.eq("Somewhere 2"),
                        competitions::announcement.eq("http://example.com/2"),
                    ),
                ])
                .execute(conn)?;
            competitions::table
                .select((competitions::id, competitions::name))
                .load::<(Id, String)>(conn)
        })
        .await
        .unwrap();
    // Here we need to implement the actual test
    // We need to perform the following steps:
    // 1. Use axums oneshot api to fetch the competition list
    // 2. Verify that we get back a successful response
    // 3. Extract the response as string
    // 4. Use insta to store a snapshot of the returned HTML
    // 5. Use simple string matching to verify that 2 links are include
    // 6. (Bonus) Verify that the links match the following scheme: `/{competition_id}/registration_list.html"`
    //    and that they match the inserted data
    //
    // You can follow the example in `lib.rs` for the the first 3 steps
    panic!("Implement the actual test");
}
