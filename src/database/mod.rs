pub mod diesel_ext;
pub mod schema;
pub mod shared_models;
pub mod test_data;

/// The id type of the application
/// TODO: change this to `diesel_ext::Uuid`
pub type Id = i32;
