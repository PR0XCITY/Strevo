pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Profile(String),
    #[error("{0}")]
    Invalid(String),
    #[error("This data was saved by a newer version of Strevo. Update the app first.")]
    Newer,
    #[error("The date on the other device is ahead. Check its date and time.")]
    Ahead,
    #[error("Strevo could not read or save your data.")]
    Database(#[from] rusqlite::Error),
    #[error("Strevo could not reach its data folder.")]
    File(#[from] std::io::Error),
    #[error("Some saved data could not be read.")]
    Stored(#[from] serde_json::Error),
}
