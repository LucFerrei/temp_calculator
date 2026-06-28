use super::{Conversion, TempError};

#[derive(Debug, PartialEq)]
pub struct Kelvin {
    pub temp: f64
}

impl Kelvin {
   pub fn new(temp: f64) -> Result<Self, TempError>{
       if temp < 0.0 {
           return Err(TempError::InvalidTemp);
       }

       Ok(Self { temp })
   } 
    
   pub fn kelvin_to_celsius(&self) -> f64 {
       self.temp - 273.15
   }

   pub fn kelvin_to_fahrenheit(&self) -> f64 {
        1.8 * (self.temp - 273.15) + 32.0
   }
}


impl Conversion for Kelvin {
    fn temp(&self) -> f64 {
        self.temp
    }

    fn convert(&self, unit: &str) -> Result<f64, TempError> {        
        match unit {
            "K" => Ok(self.temp()),
            "C" => Ok(self.kelvin_to_celsius()),
            "F" => Ok(self.kelvin_to_fahrenheit()),
            _ => Err(TempError::InvalidUnit)
        }
    } 
}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case1() {
        let kelvin = Kelvin::new(273.15).unwrap();
        let result = kelvin.convert("C").unwrap();
        let expect = 0.0;

        assert!( (result - expect).abs() < f64::EPSILON )
    }

    #[test]
    fn case2() {
        let kelvin = Kelvin::new(273.15).unwrap();
        let result = kelvin.convert("F").unwrap();
        let expect = 32.0;

        assert!( (result - expect).abs() < f64::EPSILON )
    }

    #[test]
    fn case3() {
        let kelvin = Kelvin::new(240.0).unwrap();
        let result = kelvin.convert("Fksdajf");

        assert_eq!(result, Err(TempError::InvalidUnit))
    }

    #[test]
    fn case4() {
        let kelvin = Kelvin::new(-20.4);

        assert_eq!(kelvin, Err(TempError::InvalidTemp))
    }

    #[test]
    fn case5() {
        let kelvin = Kelvin::new(273.15).unwrap();
        let result = kelvin.convert("K").unwrap();
        let expect = 273.15;

        assert!( (result - expect).abs() < f64::EPSILON )
    }
}
