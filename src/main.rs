use std::{num::ParseIntError, str};

pub fn hex_to_bin(s: &str) -> Result<Vec<u8>, ParseIntError> {
    let mut res: Vec<u8> = Vec::new();
    // Check if chars are valid hex chars
    //
    // Convert hex chars bytewise
    let mut i = 0;
    while i < (s.len() - 1) {
        println!("{}", &s[i..(i + 2)]);
        let b = match u8::from_str_radix(&s[i..i + 2], 16) {
            Ok(b) => b,
            Err(e) => return Err(e),
        };
        res.push(b);
        i = i + 2;
    }

    // return result
    return Ok(res);
}

fn main() {
    let s = "ffeedd12";
    hex_to_bin(s).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hex_to_bin() {
        let s = "ff";
        let e: Vec<u8> = vec![0xff];
        let r = hex_to_bin(s).unwrap();
        assert_eq!(r, e);
    }
}
