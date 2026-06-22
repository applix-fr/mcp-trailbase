pub mod auth;
pub mod endpoints;
pub mod instance;
pub mod records;
pub mod schema;

pub use auth::AuthRepository;
pub use endpoints::EndpointRepository;
pub use instance::InstanceRepository;
pub use records::RecordRepository;
pub use schema::SchemaRepository;

// Les mocks sont disponibles en test (crate local) ou via feature flag test-utils (downstream)
#[cfg(any(test, feature = "test-utils"))]
pub mod mocks;
