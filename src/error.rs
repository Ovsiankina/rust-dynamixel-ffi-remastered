pub type Error = Box<dyn std::error::Error>; // For early dev
pub type Result<T> = core::result::Result<T, Error>;
