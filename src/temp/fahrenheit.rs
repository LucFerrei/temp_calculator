use super::{Conversion, TempError};

#[derive(Debug)]
pub struct Fahrenheit {
    pub temp: f64
}

impl Fahrenheit {
   pub fn new(temp: f64) -> Result<Self, TempError>{
       Ok(Self { temp })
   } 
    
   pub fn fahrenheit_to_kelvin(&self) -> f64 {
       ((self.temp - 32.0) / 1.8) + 273.15
   }

   pub fn fahrenheit_to_celsius(&self) -> f64 {
       (self.temp - 32.0) / 1.8 
   }
}


impl Conversion for Fahrenheit {
    fn temp(&self) -> f64 {
        self.temp
    }

    fn convert(&self, unit: &str) -> Result<f64, TempError> {        
        match unit {
            "K" => Ok(self.fahrenheit_to_kelvin()),
            "C" => Ok(self.fahrenheit_to_celsius()),
            "F" => Ok(self.temp()),
            _ => Err(TempError::InvalidUnit)
        }
    } 
}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let fahrenheit = Fahrenheit::new(50.0).unwrap();
        let result = fahrenheit.convert("C").unwrap();
        let expect = 10.0;

        assert!( (result - expect).abs() < f64::EPSILON )
    }

    #[test]
    fn case2() {
        let fahrenheit = Fahrenheit::new(212.0).unwrap();
        let result = fahrenheit.convert("K").unwrap();
        let expect = 373.15;

        assert!( (result - expect).abs() < f64::EPSILON )
    }

    #[test]
    fn case3() {
        let fahrenheit = Fahrenheit::new(240.0).unwrap();
        let result = fahrenheit.convert("Fksdajf");

        assert_eq!(result, Err(TempError::InvalidUnit))
    }

    #[test]
    fn case4() {
        let fahrenheit = Fahrenheit::new(373.15).unwrap();
        let result = fahrenheit.convert("F").unwrap();
        let expect = 373.15;

        assert!( (result - expect).abs() < f64::EPSILON )
    }
}


