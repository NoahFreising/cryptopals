use std::collections::HashMap;

use crate::{bytes_to_hex, hex_to_bytes};

fn xor_single_byte_hex(input: String, key: String) -> String {
    let in_bytes = hex_to_bytes(input).expect("input needs to be valid hex");
    let key_bytes = hex_to_bytes(key).expect("key needs to be valid hex");
    let key_byte = key_bytes.first().expect("key needs at least one byte");
    bytes_to_hex(xor_single_byte(in_bytes, *key_byte))
}

fn xor_single_byte(input: Vec<u8>, key: u8) -> Vec<u8> {
    input.iter().map(|b| b ^ key).collect()
}

fn calculate_char_freq(input: String) -> HashMap<char, f32> {
    let input = input.to_lowercase();
    let len = input.len() as f32;
    let mut count: HashMap<char, u32> = HashMap::new();

    if input.len() == 0 {
        panic!("Length of input must be more than 0");
    }

    // initialize hashmap with zeroes for all chars
    for b in 'a'..'z' {
        count.insert(b, 0u32);
    }

    let chars = input.chars();
    for c in chars {
        let old_count: u32 = match count.get(&c) {
            Some(c) => *c,
            None => 0,
        };
        count.insert(c, old_count + 1);
    }
    let mut frequency = HashMap::new();
    for c in 'a'..'z' {
        let char_count = *count.get(&c).unwrap() as f32;
        frequency.insert(c, char_count / len);
    }
    frequency
}

fn score_freq(expected: HashMap<char, f32>, actual: HashMap<char, f32>) -> f32 {
    ('a'..'z')
        .map(|c| {
            let e = *expected.get(&c).unwrap();
            let a = *actual.get(&c).unwrap();
            return (e - a).powi(2).sqrt();
        })
        .reduce(|a, b| a + b)
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_xor_single_byte_hex() {
        let input = String::from("bbbbbb");
        let key = String::from("11");
        let e = String::from("aaaaaa");
        let r = xor_single_byte_hex(input, key);
        assert_eq!(r, e);
    }

    #[test]
    fn test_calculate_char_freq() {
        let input = String::from("aabacc");
        let r = calculate_char_freq(input);
        assert_eq!(0.5, *r.get(&'a').unwrap());
    }
}
