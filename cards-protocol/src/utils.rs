use crate::error::ProtocolError;
use serde::{Deserialize, Serialize};

#[allow(unreachable_code)]
pub fn serialize<T: Serialize>(value: &T) -> Result<Vec<u8>, ProtocolError> {
    #[cfg(feature = "json")]
    return serde_json::to_vec(value).map_err(ProtocolError::Json);

    Err(ProtocolError::NoSerdeFeatureEnabled)
}

#[allow(unreachable_code)]
pub fn deserialize<'de, T: Deserialize<'de>>(bytes: &'de [u8]) -> Result<T, ProtocolError> {
    #[cfg(feature = "json")]
    return serde_json::from_slice(bytes).map_err(ProtocolError::Json);

    Err(ProtocolError::NoSerdeFeatureEnabled)
}
