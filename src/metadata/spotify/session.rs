use data_encoding::BASE32_NOPAD;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use totp_lite::{Sha1, totp_custom};

pub(super) const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36";
pub(super) const HOME: &str = "https://open.spotify.com";
const TOKEN_URL: &str = "https://open.spotify.com/api/token";
const CLIENT_TOKEN_URL: &str = "https://clienttoken.spotify.com/v1/clienttoken";
const SECRETS_URL: &str =
    "https://code.thetadev.de/ThetaDev/spotify-secrets/raw/branch/main/secrets/secretDict.json";

const BUNDLED_SECRETS: &[(u32, &[u8])] = &[
    (
        59,
        &[
            123, 105, 79, 70, 110, 59, 52, 125, 60, 49, 80, 70, 89, 75, 80, 86, 63, 53, 123, 37,
            117, 49, 52, 93, 77, 62, 47, 86, 48, 104, 68, 72,
        ],
    ),
    (
        60,
        &[
            79, 109, 69, 123, 90, 65, 46, 74, 94, 34, 58, 48, 70, 71, 92, 85, 122, 63, 91, 64, 87,
            87,
        ],
    ),
    (
        61,
        &[
            44, 55, 47, 42, 70, 40, 34, 114, 76, 74, 50, 111, 120, 97, 75, 76, 94, 102, 43, 69, 49,
            120, 118, 80, 64, 78,
        ],
    ),
];

#[derive(Debug, Deserialize)]
struct TokenResponse {
    #[serde(rename = "accessToken")]
    access_token: String,
    #[serde(rename = "accessTokenExpirationTimestampMs", default)]
    expires_at_ms: u64,
    #[serde(rename = "clientId", default)]
    client_id: String,
}

#[derive(Debug, Deserialize)]
struct ClientTokenResponse {
    granted_token: GrantedToken,
}

#[derive(Debug, Deserialize)]
struct GrantedToken {
    token: String,
}

#[derive(Clone)]
pub(super) struct Session {
    pub access_token: String,
    pub client_token: String,
    pub client_version: String,
    expires_at_ms: u64,
    fetched_at_ms: u64,
}

impl Session {
    pub(super) fn is_fresh(&self) -> bool {
        now_ms() + 30_000 < self.expires_at_ms.min(self.fetched_at_ms + 1_800_000)
    }
}

pub(super) fn bundled_secrets() -> BTreeMap<u32, Vec<u8>> {
    BUNDLED_SECRETS
        .iter()
        .map(|&(version, bytes)| (version, bytes.to_vec()))
        .collect()
}

pub(super) async fn refresh_secrets(http: &reqwest::Client, secrets: &mut BTreeMap<u32, Vec<u8>>) {
    let Ok(response) = http.get(SECRETS_URL).send().await else {
        return;
    };
    if !response.status().is_success() {
        return;
    }
    let Ok(raw) = response.json::<BTreeMap<String, Vec<u8>>>().await else {
        return;
    };
    for (version, cipher) in raw {
        if let Ok(version) = version.parse::<u32>()
            && cipher.len() >= 16
        {
            secrets.insert(version, cipher);
        }
    }
}

pub(super) async fn fetch(
    http: &reqwest::Client,
    secrets: &BTreeMap<u32, Vec<u8>>,
) -> Result<Session, crate::Error> {
    let html = http
        .get(HOME)
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .send()
        .await?
        .text()
        .await?;
    let client_version = super::bundle::app_server_config(&html)
        .and_then(|cfg| cfg.get("clientVersion")?.as_str().map(str::to_owned))
        .ok_or_else(|| crate::Error::Spotify("missing clientVersion in appServerConfig".into()))?;

    let now = now_ms() / 1000;
    let mut last_error = None;
    for (&version, cipher) in secrets.iter().rev() {
        let ver = version.to_string();
        let code = totp_code(&totp_secret_b32(cipher), now);
        let response = http
            .get(TOKEN_URL)
            .query(&[
                ("reason", "init"),
                ("productType", "web-player"),
                ("totp", code.as_str()),
                ("totpVer", ver.as_str()),
                ("totpServer", code.as_str()),
            ])
            .header(reqwest::header::USER_AGENT, USER_AGENT)
            .header(reqwest::header::ACCEPT, "application/json")
            .header(reqwest::header::REFERER, format!("{HOME}/"))
            .header("App-Platform", "WebPlayer")
            .send()
            .await?;
        let status = response.status();
        let body = response.text().await?;
        if !status.is_success() {
            last_error = Some(crate::Error::Spotify(format!("HTTP {status}: {body}")));
            continue;
        }
        let token: TokenResponse =
            serde_json::from_str(&body).map_err(|_| crate::Error::InvalidResponse)?;
        let fetched_at_ms = now_ms();
        let expires_at_ms = if token.expires_at_ms > 0 {
            token.expires_at_ms
        } else {
            fetched_at_ms + 3_600_000
        };
        let client_token = fetch_client_token(http, &client_version, &token.client_id).await?;
        return Ok(Session {
            access_token: token.access_token,
            client_token,
            client_version,
            expires_at_ms,
            fetched_at_ms,
        });
    }
    Err(last_error.unwrap_or_else(|| crate::Error::Spotify("no TOTP secrets available".into())))
}

async fn fetch_client_token(
    http: &reqwest::Client,
    client_version: &str,
    client_id: &str,
) -> Result<String, crate::Error> {
    let body = serde_json::json!({
        "client_data": {
            "client_version": client_version,
            "client_id": client_id,
            "js_sdk_data": {
                "device_brand": "unknown",
                "device_model": "unknown",
                "os": "windows",
                "os_version": "NT 10.0",
                "device_id": format!("{:032x}", device_id()),
                "device_type": "computer",
            }
        }
    });
    let response = http
        .post(CLIENT_TOKEN_URL)
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .header(reqwest::header::ACCEPT, "application/json")
        .header(reqwest::header::ORIGIN, HOME)
        .json(&body)
        .send()
        .await?;
    let status = response.status();
    let text = response.text().await?;
    if !status.is_success() {
        return Err(crate::Error::Spotify(format!("HTTP {status}: {text}")));
    }
    let parsed: ClientTokenResponse =
        serde_json::from_str(&text).map_err(|_| crate::Error::InvalidResponse)?;
    if parsed.granted_token.token.is_empty() {
        return Err(crate::Error::Spotify("empty client token".into()));
    }
    Ok(parsed.granted_token.token)
}

fn totp_secret_b32(cipher: &[u8]) -> String {
    let decimal: String = cipher
        .iter()
        .enumerate()
        .map(|(i, b)| (b ^ (((i % 33) + 9) as u8)).to_string())
        .collect();
    BASE32_NOPAD.encode(decimal.as_bytes())
}

fn totp_code(secret_b32: &str, unix_seconds: u64) -> String {
    let key = BASE32_NOPAD
        .decode(secret_b32.as_bytes())
        .expect("valid base32 secret");
    totp_custom::<Sha1>(30, 6, &key, unix_seconds)
}

fn device_id() -> u128 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_nanos();
    let addr = &nanos as *const u128 as u128;
    nanos.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(addr)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const V61: [u8; 26] = [
        44, 55, 47, 42, 70, 40, 34, 114, 76, 74, 50, 111, 120, 97, 75, 76, 94, 102, 43, 69, 49,
        120, 118, 80, 64, 78,
    ];

    #[test]
    fn totp_matches_known_vector() {
        let secret = totp_secret_b32(&V61);
        assert_eq!(
            secret,
            "GM3TMMJTGYZTQNZVGM4DINJZHA4TGOBYGMZTCMRTGEYDSMJRHE4TEOBUG4YTCMRUGQ4DQOJUGQYTAMRRGA2TCMJSHE3TCMBY"
        );
        assert_eq!(totp_code(&secret, 1_700_000_000), "371599");
    }
}
