//! Local arithmetic reference, not a proof checker.
#[path = "../src/rates.rt"]
mod rates;
pub use rates::{Error, Report, SCALE, basis, funding, premium, premium_twap};
mod clamp {
    pub fn bounded(value: i128, lo: i128, hi: i128) -> i128 {
        value.clamp(lo, hi)
    }
}
