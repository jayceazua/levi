use std::str::FromStr;

use rust_decimal::Decimal;

pub fn dec(raw: &str) -> Decimal {
    Decimal::from_str(raw).expect("valid decimal literal")
}
