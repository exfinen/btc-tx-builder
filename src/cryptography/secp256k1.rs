use super::{field::Field, point::Point};
use rug::Integer;

pub struct Secp256k1;

impl Secp256k1 {
  pub fn base_field() -> Field {
    let p = Integer::from(
      Integer::parse_radix(
        b"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEFFFFFC2F",
        16,
      ).unwrap()
    );
    Field::new(&p)
  }

  #[allow(dead_code)]
  pub fn scalar_group() -> Field {
    let n = Integer::from(
      Integer::parse_radix(
        b"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141",
        16,
      ).unwrap()
    );
    Field::new(&n)
  }

#[allow(dead_code)]
  pub fn g() -> Point {
    let f = Secp256k1::base_field();
    let x = Integer::from(
      Integer::parse_radix(
        b"79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798",
        16,
      ).unwrap()
    );
    let y = Integer::from(
      Integer::parse_radix(
        b"483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8",
        16,
      ).unwrap()
    );
    Point::Coord { x: f.element(&x), y: f.element(&y) }
  }
}
