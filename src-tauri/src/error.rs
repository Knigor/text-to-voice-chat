use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, thiserror::Error)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AppError {
    #[error("Voice not installed")]
    NotInstalled,
    #[error("Voice model is invalid")]
    InvalidModel,
    #[error("Download failed")]
    DownloadFailed,
    #[error("Could not read or write local files")]
    Storage,
    #[error("Operation already in progress")]
    Busy,
    #[error("Invalid or empty text")]
    InvalidText,
    #[error("Speech synthesis failed")]
    Synthesis,
    #[error("Output device is unavailable")]
    OutputUnavailable,
    #[error("Recording device is unavailable")]
    MicrophoneUnavailable,
    #[error("Worker unavailable")]
    Worker,
}

impl From<std::io::Error> for AppError {
    fn from(_: std::io::Error) -> Self {
        Self::Storage
    }
}

pub type AppResult<T> = Result<T, AppError>;
