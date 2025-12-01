#[derive(Debug, thiserror::Error)]
pub enum ProtocolError {
    #[cfg(feature = "json")]
    #[error("Json error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("No SerDe feature enabled")]
    NoSerdeFeatureEnabled,
}
