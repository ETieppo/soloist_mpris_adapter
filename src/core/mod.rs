pub mod dtos;
pub mod endpoint;
pub mod enums;
pub mod soloist;
pub mod state;

pub type AdapterResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
