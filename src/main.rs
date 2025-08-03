use std::num::ParseIntError;

// NOTE: Everything here assumes big endianess

pub fn hex_to_bin(s: String) -> Result<Vec<u8>, ParseIntError> {
    let mut res: Vec<u8> = Vec::new();
    // Check if chars are valid hex chars
    // TODO: implement for style

    // Convert hex chars bytewise
    let mut i = 0;
    while i < (s.len() - 1) {
        // println!("{}", &s[i..(i + 2)]);
        let b = match u8::from_str_radix(&s[i..i + 2], 16) {
            Ok(b) => b,
            Err(e) => return Err(e),
        };
        res.push(b);
        i = i + 2;
    }

    // return result
    Ok(res)
}

pub fn byte_to_bits(input: u8) -> Vec<bool> {
    let mut res: Vec<bool> = Vec::new();
    let mut n = 7;
    while n >= 0 {
        // println!("{}", (input & (1 << n) != 0));
        res.push(input & (1 << n) != 0);
        n = n - 1;
    }
    res
}

pub fn bytes_to_bits(input: &Vec<u8>) -> Vec<bool> {
    let mut res: Vec<bool> = Vec::new();
    for byte in input {
        // println!("{}", byte);
        let bv = byte_to_bits(*byte);
        res.extend(bv);
    }
    res
}

fn bool_slice_to_u8(input: &[bool]) -> u8 {
    let mut n = 0;
    let mut res: u8 = 0;
    let base: u8 = 2;
    println!("input.len(): {}", input.len());
    while n < input.len() {
        res += if input[n] {
            base.pow((input.len() - 1 - n) as u32)
        } else {
            0
        };
        n = n + 1;
    }
    res
}

pub fn bin_to_base64(input: &Vec<u8>) -> String {
    // NOTE: see https://datatracker.ietf.org/doc/html/rfc4648#section-4 for details

    // Group bytes in 6-bit and pad accordingly
    let mut bits = bytes_to_bits(input);
    // pad to multiple of 6 for base64
    let mut r = bits.len() % 6;
    while r != 0 {
        bits.push(false);
        r = r - 1;
    }
    // group
    let grouped: Vec<u8> = (0..bits.len() - 1)
        .step_by(6)
        .map(|i| bool_slice_to_u8(&bits[i..i + 6]))
        .collect();
    // Convert to base64-alphabet
    let output: String = grouped
        .iter()
        .map(|&b| {
            if b < 26 {
                (b + 65) as char
            } else if b < 52 {
                (b + 71) as char
            } else if b < 62 {
                (b - 4) as char
            } else {
                match b {
                    62 => '+',
                    63 => '/',
                    _ => panic!("Unexpected value {}", b),
                }
            }
        })
        .collect();

    // TODO: pad length to multiple of 4

    output
}

pub fn hex_to_base64(input: String) -> String {
    let bin = hex_to_bin(input).unwrap();
    bin_to_base64(&bin)
}

fn main() {
    let s = String::from("ffeedd12");
    hex_to_bin(s).unwrap();
    byte_to_bits(0xaf);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hex_to_bin() {
        let s = String::from("ff");
        let e: Vec<u8> = vec![0xff];
        let r = hex_to_bin(s).unwrap();
        assert_eq!(r, e);
        let s = String::from("0faeff00");
        let e: Vec<u8> = vec![0x0f, 0xae, 0xff, 0x00];
        let r = hex_to_bin(s).unwrap();
        assert_eq!(r, e);
    }

    #[test]
    fn test_byte_to_bits() {
        let b = 0xff;
        let e: Vec<bool> = vec![true, true, true, true, true, true, true, true];
        let r = byte_to_bits(b);
        assert_eq!(r, e);
        let b = 0xa0;
        let e: Vec<bool> = vec![true, false, true, false, false, false, false, false];
        let r = byte_to_bits(b);
        assert_eq!(r, e);
    }

    #[test]
    fn test_bytes_to_bits() {
        let b: Vec<u8> = vec![0xff, 0xa0];
        let e: Vec<bool> = vec![
            true, true, true, true, true, true, true, true, true, false, true, false, false, false,
            false, false,
        ];
        let r = bytes_to_bits(&b);
        assert_eq!(r, e);
    }

    #[test]
    fn test_bool_slice_to_u8() {
        let b: Vec<bool> = vec![true, false, true, false, true, false];
        let r = bool_slice_to_u8(&b[0..6]);
        let e: u8 = 42;
        assert_eq!(r, e);
    }

    #[test]
    fn test_hex_to_base64() {
        let hex = String::from("ffaaee");
        let r = hex_to_base64(hex);
        let e = String::from("/6ru");
        assert_eq!(r, e);
    }

    #[test]
    fn challenge() {
        let input = String::from(
            "49276d206b696c6c696e6720796f757220627261696e206c696b65206120706f69736f6e6f7573206d757368726f6f6d",
        );
        let e = String::from("SSdtIGtpbGxpbmcgeW91ciBicmFpbiBsaWtlIGEgcG9pc29ub3VzIG11c2hyb29t");
        let r = hex_to_base64(input);
        assert_eq!(r, e);
    }
}
