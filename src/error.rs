use thiserror::Error;

#[derive(Error, Debug)]
pub enum ChatBotError {
    #[error("API Key not found. Please set OPENAI_API_KEY environment variable")]
    MissingApiKey,

    #[error("HTTP error: {0}")]
    HttpError(#[from] reqwest::Error),

    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("Readline error: {0}")]
    ReadlineError(#[from] rustyline::error::ReadlineError),

    #[error("API error: {0}")]
    ApiError(String),

    #[error("Invalid response: {0}")]
    InvalidResponse(String),
}
