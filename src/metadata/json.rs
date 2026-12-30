use crate::Error;
use serde::de::DeserializeOwned;
use serde_json::Value;

pub(crate) fn string(value: &Value, pointer: &str) -> Option<String> {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

pub(crate) async fn get_json<T: DeserializeOwned>(
    request: reqwest::RequestBuilder,
) -> Result<T, Error> {
    Ok(request.send().await?.error_for_status()?.json().await?)
}
