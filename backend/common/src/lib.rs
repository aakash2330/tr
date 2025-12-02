use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct BinanceKline {
    pub t: u64,
    pub s: String,

    #[serde(deserialize_with = "parse_decimal_to_u32")]
    pub c: u32,

    pub n: u32,
}

// Custom deserializer to parse decimal string to u32
fn parse_decimal_to_u32<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::Error;
    let s = String::deserialize(deserializer)?;
    // Parse as f64 first, then truncate to u32
    let f: f64 = s.parse().map_err(Error::custom)?;
    Ok(f as u32)
}
