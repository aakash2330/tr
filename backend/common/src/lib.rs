use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BinanceKline {
    pub t: u64,
    pub s: String,

    #[serde(deserialize_with = "str_to_f64")]
    pub c: f64,

    #[serde(deserialize_with = "str_to_f64")]
    pub o: f64,

    #[serde(deserialize_with = "str_to_f64")]
    pub h: f64,

    #[serde(deserialize_with = "str_to_f64")]
    pub l: f64,
    pub n: u32,
}

fn str_to_f64<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de::Visitor;
    use std::fmt;

    struct F64Visitor;

    impl<'de> Visitor<'de> for F64Visitor {
        type Value = f64;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("a string or number representing an f64")
        }

        fn visit_str<E>(self, value: &str) -> Result<f64, E>
        where
            E: serde::de::Error,
        {
            value.parse::<f64>().map_err(serde::de::Error::custom)
        }

        fn visit_f64<E>(self, value: f64) -> Result<f64, E>
        where
            E: serde::de::Error,
        {
            Ok(value)
        }
    }

    deserializer.deserialize_any(F64Visitor)
}

pub const STREAM: &str = "binance_stream";
pub const GROUP: &str = "binance_stream_group";
pub const BATCH_DURATION: u64 = 10; //secs
pub const BINANCE_WS_URL: &str = "wss://stream.binance.com:9443/ws";
