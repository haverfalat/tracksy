use tracksy::{Kind, Provider, Tracksy};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let query = args
        .next()
        .unwrap_or_else(|| "Daft Punk One More Time".into());
    let kind = if args.next().as_deref() == Some("album") {
        Kind::Album
    } else {
        Kind::Track
    };
    let result = Tracksy::new()?
        .search(
            &query,
            kind,
            10,
            "US",
            &[
                Provider::Deezer,
                Provider::Itunes,
                Provider::Soundcloud,
                Provider::YoutubeMusic,
                Provider::Spotify,
            ],
        )
        .await?;
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}
