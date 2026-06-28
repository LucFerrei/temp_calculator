use super::{Conversion, TempError};

#[derive(Debug)]
pub struct Celsius {
    pub temp: f64
}

impl Celsius {
   pub fn new(temp: f64) -> Result<Self, TempError>{
       Ok(Self { temp })
   } 
    
   pub fn celsius_to_kelvin(&self) -> f64 {
       self.temp + 273.15
   }

   pub fn celsius_to_fahrenheit(&self) -> f64 {
       (self.temp * 1.8) + 32.0 
   }
}


impl Conversion for Celsius {
    fn temp(&self) -> f64 {
        self.temp
    }

    fn convert(&self, unit: &str) -> Result<f64, TempError> {        
        match unit {
            "K" => Ok(self.celsius_to_kelvin()),
            "C" => Ok(self.temp()),
            "F" => Ok(self.celsius_to_fahrenheit()),
            _ => Err(TempError::InvalidUnit)
        }
    } 
}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let celsius = Celsius::new(50.0).unwrap();
        let result = celsius.convert("F").unwrap();
        let expect = 122.0;

        assert!( (result - expect).abs() < f64::EPSILON )
    }

    #[test]
    fn case2() {
        let celsius = Celsius::new(100.0).unwrap();
        let result = celsius.convert("K").unwrap();
        let expect = 373.15;

        assert!( (result - expect).abs() < f64::EPSILON )
    }

    #[test]
    fn case3() {
        let celsius = Celsius::new(240.0).unwrap();
        let result = celsius.convert("Fksdajf");

        assert_eq!(result, Err(TempError::InvalidUnit))
    }

    #[test]
    fn case4() {
        let celsius = Celsius::new(373.15).unwrap();
        let result = celsius.convert("C").unwrap();
        let expect = 373.15;

        assert!( (result - expect).abs() < f64::EPSILON )
    }
}
