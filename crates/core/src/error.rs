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

impl Error {
    pub fn trace(&self) -> String {
        match self {
            Error::Profile(_) => "file refused".into(),
            Error::Invalid(_) => "input refused".into(),
            Error::Newer => "data from a newer version".into(),
            Error::Ahead => "clock ahead".into(),
            Error::Database(e) => format!("database {e:?}"),
            Error::File(e) => trace_io(e),
            Error::Stored(e) => {
                format!("stored {:?} {}:{}", e.classify(), e.line(), e.column())
            }
        }
    }
}

pub(crate) fn trace_io(e: &std::io::Error) -> String {
    match e.raw_os_error() {
        Some(n) => format!("file {:?} {n}", e.kind()),
        None => format!("file {:?}", e.kind()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::SyncError;

    #[test]
    fn a_log_line_never_holds_the_users_words() {
        let bad = serde_json::from_str::<u32>("\"Secret course\"").unwrap_err();
        assert!(bad.to_string().contains("Secret course"));
        let l = [
            Error::Profile("Secret course".into()),
            Error::Invalid("Secret course".into()),
            Error::Stored(bad),
            std::io::Error::other("Secret course").into(),
        ];
        for e in l {
            assert!(!e.trace().contains("Secret"), "{}", e.trace());
            let s = SyncError::from(e).trace();
            assert!(!s.contains("Secret") && !s.is_empty(), "{s}");
        }
    }
}
