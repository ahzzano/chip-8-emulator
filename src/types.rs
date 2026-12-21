use std::{ops::Sub, sync::mpsc::Iter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bitmap8(u8);

pub struct BitmapIterator {
    value: u8,
    size: u16,
    bit: usize,
}

impl Iterator for BitmapIterator {
    type Item = bool;

    fn next(&mut self) -> Option<Self::Item> {
        let bit = self.bit as u16;
        if bit < self.size {
            let mask = 1 << (self.size.sub(bit).sub(1));
            self.bit += 1;
            let bit_value = self.value & mask != 0;
            Some(bit_value)
        } else {
            None
        }
    }
}

impl Bitmap8 {
    pub fn new(raw: u8) -> Self {
        Self(raw)
    }

    pub fn get(&self, index: u8) -> bool {
        assert!(index < 8, "Bit index out of bounds");
        (self.0 >> index) & 1 == 1
    }

    pub fn set(&mut self, index: u8, value: bool) {
        assert!(index < 8, "Bit index out of bounds");
        if value {
            self.0 |= 1 << index;
        } else {
            self.0 &= !(1 << index);
        }
    }
}

impl IntoIterator for Bitmap8 {
    type Item = bool;

    type IntoIter = BitmapIterator;

    fn into_iter(self) -> Self::IntoIter {
        BitmapIterator {
            value: self.0,
            size: 8,
            bit: 0,
        }
    }
}

impl From<u8> for Bitmap8 {
    fn from(value: u8) -> Self {
        Self(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits(raw: u8) -> Vec<bool> {
        Bitmap8::new(raw).into_iter().collect()
    }

    #[test]
    fn iterator_yields_8_items() {
        assert_eq!(bits(0).len(), 8);
    }

    #[test]
    fn iterator_is_msb_first() {
        let v = bits(0b1000_0000);
        assert!(v[0]);
        assert!(v[1..].iter().all(|&b| !b));
    }

    #[test]
    fn iterator_reaches_lsb() {
        let v = bits(0b0000_0001);
        assert!(v[7]);
        assert!(v[..7].iter().all(|&b| !b));
    }

    #[test]
    fn iterator_mixed_pattern() {
        let expected: Vec<bool> = "10101100".chars().map(|c| c == '1').collect();
        assert_eq!(bits(0b1010_1100), expected);
    }

    #[test]
    fn iterator_all_zeros_and_all_ones() {
        assert!(bits(0).iter().all(|&b| !b));
        assert!(bits(0xFF).iter().all(|&b| b));
    }

    #[test]
    fn iterator_matches_get_in_reverse() {
        let map = Bitmap8::new(0b0110_1001);
        for (i, bit) in map.into_iter().enumerate() {
            assert_eq!(bit, map.get(7 - i as u8), "mismatch at position {i}");
        }
    }

    #[test]
    fn set_and_get_round_trip() {
        let mut map = Bitmap8::new(0);
        map.set(3, true);
        map.set(0, true);
        map.set(3, false);
        assert_eq!(map, Bitmap8::new(1));
        assert!(map.get(0) && !map.get(3));
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn get_out_of_bounds_panics() {
        Bitmap8::new(0).get(8);
    }
}
