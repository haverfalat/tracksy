use clap::Args;

#[derive(Args)]
pub struct SearchArgs {
    /// Country storefront, such as US or HU
    #[arg(long)]
    pub country: Option<String>,
    /// Search budget in seconds per metadata provider
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=3600))]
    pub search_timeout: Option<u32>,
    /// Metadata providers, separated by commas
    #[arg(long, value_delimiter = ',')]
    pub providers: Option<Vec<String>>,
    /// Search results requested per provider
    #[arg(long, default_value_t = 10, value_parser = clap::value_parser!(u8).range(1..=50))]
    pub limit: u8,
}
