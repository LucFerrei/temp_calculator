// uses
use thiserror::Error;

// mod declarations
pub mod celsius;
pub mod fahrenheit;
pub mod kelvin;

#[derive(Debug, Error, PartialEq)]
pub enum TempError {
    #[error("Invalid Temperature")] 
    InvalidTemp,

    #[error("Invalid Unit")]
    InvalidUnit
}

pub trait Conversion {
    fn temp(&self) -> f64;
    fn convert(&self, unit: &str) -> Result<f64, TempError>;
}
