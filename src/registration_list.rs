//! Render a list of all participants for a specific competition grouped by races
use crate::app_state::{self, AppState};
use crate::database::schema::{categories, participants, races, special_categories, starts};
use crate::database::shared_models::{
    Competition, Race, SpecialCategories, SpecialCategoryPerParticipant,
};
use crate::database::Id;
use crate::errors::{Error, Result};
use axum::extract::Path;
use axum::response::Html;
use axum::Router;
use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use serde::Serialize;
use time::PrimitiveDateTime;

pub fn routes() -> Router<app_state::State> {
    Router::new().route(
        "/{event_id}/registration_list.html",
        axum::routing::get(render_registration_list),
    )
}

/// Data for a specific participants
#[derive(Queryable, Selectable, Debug, serde::Serialize, Identifiable)]
#[diesel(table_name = participants)]
#[diesel(check_for_backend(Sqlite))]
pub struct ParticipantEntry {
    /// id of the participant
    #[serde(skip)]
    id: Id,
    /// first name of the participant
    first_name: String,
    /// last name of the participant
    last_name: String,
    /// club of the participant
    club: Option<String>,
    /// birth year of the participant
    birth_year: i32,
    /// start time for this participant
    #[diesel(select_expression = starts::time)]
    start_time: PrimitiveDateTime,
    /// category label for this participant
    #[diesel(select_expression = categories::label)]
    class: String,
    /// name of the race the participant participantes in
    #[serde(skip)]
    #[diesel(select_expression = races::name)]
    race_name: String,
}

#[derive(Debug, serde::Serialize)]
struct ParticipantEntryWithSpecialCategory {
    /// inner participant data
    #[serde(flatten)]
    participant: ParticipantEntry,
    /// a list of flags whether a participant is part of a special category or not
    /// the order of this list is expected to match the order of ParticipantsPerRace::special_categories
    special_categories: Vec<bool>,
}

#[derive(Debug, serde::Serialize)]
struct ParticipantsPerRace {
    /// Name of the race
    race_name: String,
    /// A list of participants for this race ordered by age
    participants: Vec<ParticipantEntryWithSpecialCategory>,
    /// A list of special categories for this race
    special_categories: Vec<SpecialCategories>,
}

/// Data used to render the participant list
///
/// See `templates/registration_list.html` for the relevant template
#[derive(Serialize)]
struct RegistrationListData {
    /// race specific participant data
    race_map: Vec<ParticipantsPerRace>,
    /// general information about the competition
    competition_info: Competition,
}
// This requires a simple query to just load
// the competition data for a given competition id
//
// Make sure to use `Competition::query()` to construct
// the right query
//
// You can use `diesel::prelude::OptionalExtension::optional()
// to turn a `NotFound` result into an `Option`
fn fetch_competition(
    competition_id: Id,
    conn: &mut SqliteConnection,
) -> QueryResult<Option<Competition>> {
    let competition_info = Competition::query()
        .find(competition_id)
        .first(conn)
        .optional()?;
    Ok(competition_info)
}

// This function needs to fetch all races belonging to
// the given competition
//
// Again we can use `Race::query()` to construct the
// right base query
//
// We then need to filter by the given competition id (that's also part of the races table)
fn fetch_races(competition_id: Id, conn: &mut SqliteConnection) -> QueryResult<Vec<Race>> {
    let races = Race::query()
        .filter(races::competition_id.eq(competition_id))
        .load(conn)?;
    Ok(races)
}

// This function needs to fetch all participants
// including data from adjacent tables to render a big
// participant list including age and starting time at a later point
//
// For this we need to join several table (participants, starts, categories, races)
// Make sure to only be careful about the way you join these table
// as `table1.inner_join(table2).inner_join(table3)` is not
// the same as `table1.inner_join(table2.inner_join(table3))`
//
// We could adjust ParticipantEntry to provide a `query()` function
// to construct the base query, but we want to learn how to manually
// construct these queries here.
//
// Make sure to use `ParticipantEntry::as_select()` to construct
// a matching select clause in the end
fn fetch_participants(
    competition_id: Id,
    conn: &mut SqliteConnection,
) -> QueryResult<Vec<ParticipantEntry>> {
    let participants = participants::table
        .inner_join(categories::table.inner_join(starts::table.inner_join(races::table)))
        .filter(races::competition_id.eq(competition_id))
        .select(ParticipantEntry::as_select())
        .load(conn)?;
    Ok(participants)
}

// This is the bonus task, you need to fetch
// all special categories belonging to the
// fetched participants and the fetched races
//
// Finally these results need to be grouped by the corresponding
// You want to use diesels associations API here
#[allow(clippy::type_complexity)]
fn fetch_special_categories(
    participants: &[ParticipantEntry],
    races: &[Race],
    conn: &mut SqliteConnection,
) -> QueryResult<(
    Vec<Vec<SpecialCategories>>,
    Vec<Vec<SpecialCategoryPerParticipant>>,
)> {
    let special_categories = SpecialCategories::belonging_to(races)
        .select(SpecialCategories::as_select())
        .load(conn)?;
    let special_categories = special_categories.grouped_by(races);
    let special_categories_per_participant =
        SpecialCategoryPerParticipant::belonging_to(participants)
            .inner_join(special_categories::table)
            .select(SpecialCategoryPerParticipant::as_select())
            .load(conn)?;

    let special_categories_per_participant =
        special_categories_per_participant.grouped_by(participants);

    Ok((special_categories, special_categories_per_participant))
}

#[axum::debug_handler(state = app_state::State)]
async fn render_registration_list(
    state: AppState,
    Path(competition_id): Path<Id>,
) -> Result<Html<String>> {
    let (
        participant_list,
        competition_info,
        races,
        special_categories,
        special_categories_per_participant,
    ) = state
        .with_connection(move |conn| {
            let competition_info = fetch_competition(competition_id, conn)?;
            let participant_list = fetch_participants(competition_id, conn)?;
            let races = fetch_races(competition_id, conn)?;
            let (special_categories, special_categories_per_participant) =
                fetch_special_categories(&participant_list, &races, conn)?;

            Ok((
                participant_list,
                competition_info,
                races,
                special_categories,
                special_categories_per_participant,
            ))
        })
        .await?;
    let competition_info = competition_info
        .ok_or_else(|| Error::NotFound(format!("No competition for id {competition_id} found")))?;

    let mut participant_iter = participant_list
        .into_iter()
        .zip(special_categories_per_participant)
        .peekable();

    let race_map = races
        .into_iter()
        .zip(special_categories)
        .map(|(race, special_categories)| {
            let mut participants = Vec::new();
            while let Some((p, _special_categories_per_participant)) = participant_iter.peek() {
                if *p.race_name == race.name {
                    let (p, special_categories_per_participant) =
                        participant_iter.next().expect("We peeked");

                    let special_categories = special_categories
                        .iter()
                        .map(|cat| {
                            special_categories_per_participant
                                .iter()
                                .any(|c| c.special_category_id == cat.id)
                        })
                        .collect();
                    participants.push(ParticipantEntryWithSpecialCategory {
                        participant: p,
                        special_categories,
                    });
                } else {
                    break;
                }
            }
            ParticipantsPerRace {
                race_name: race.name,
                participants,
                special_categories,
            }
        })
        .collect::<Vec<_>>();

    state.render_template(
        "registration_list.html",
        RegistrationListData {
            race_map,
            competition_info,
        },
    )
}
