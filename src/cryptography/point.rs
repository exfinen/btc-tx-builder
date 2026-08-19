use super::field::{Field, Scalar};
use rug::Integer;
use std::{
  fmt,
  ops::{Add, Mul},
};

#[derive(Clone, thiserror::Error)]
pub enum Error {
  #[error("point not on secp256k1 curve")]
  NotOnCurve,
}

impl fmt::Debug for Error {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    write!(f, "point::Error::NotOnCurve")
  }
}

#[derive(Clone)]
pub enum Point {
  Coord { x: Scalar, y: Scalar },
  AtInfinity,
}

impl fmt::Debug for Point {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      Point::AtInfinity => write!(f, "Point::AtInfinity"),
      Point::Coord { x, y } => write!(f, "Point({:?}, {:?})", x, y),
    }
  }
}

impl Point {
  pub fn is_at_infinity(&self) -> bool {
    matches!(self, Point::AtInfinity)
  }

  pub fn to_compressed_sec(&self) -> Option<[u8; 33]> {
    match self {
      Point::AtInfinity => None,
      Point::Coord { x, y } => {
        let prefix = if y.n.get_bit(0) { 0x03u8 } else { 0x02u8 };
        let x_digits = x.n.to_digits::<u8>(rug::integer::Order::Msf);
        let mut sec = [0u8; 33];
        sec[0] = prefix;
        sec[33 - x_digits.len()..].copy_from_slice(&x_digits);
        Some(sec)
      }
    }
  }

  pub fn from_sec_bytes(bytes: &[u8], field: &Field) -> Result<Self, Error> {
    match bytes {
      [0x04, rest @ ..] if rest.len() == 64 => {
        let x = Integer::from_digits(&rest[..32], rug::integer::Order::Msf);
        let y = Integer::from_digits(&rest[32..], rug::integer::Order::Msf);
        Point::new(&field.element(&x), &field.element(&y))
      }
      [prefix @ (0x02 | 0x03), rest @ ..] if rest.len() == 32 => {
        let x_int = Integer::from_digits(rest, rug::integer::Order::Msf);
        let x = field.element(&x_int);
        let p = field.order();
        let x2 = Integer::from(&x.n * &x.n) % p;
        let x3 = Integer::from(x2 * &x.n) % p;
        let y_sq = (x3 + 7u32) % p;
        let mut exp = Integer::from(p);
        exp += 1u32;
        exp >>= 2u32;
        let y_candidate = y_sq.pow_mod(&exp, p).map_err(|_| Error::NotOnCurve)?;
        let y_is_odd = y_candidate.get_bit(0);
        let expected_odd = *prefix == 0x03;
        let y_int = if y_is_odd == expected_odd {
          y_candidate
        } else {
          Integer::from(p) - y_candidate
        };
        Point::new(&x, &field.element(&y_int))
      }
      _ => Err(Error::NotOnCurve),
    }
  }

  pub fn new(x: &Scalar, y: &Scalar) -> Result<Self, Error> {
    let p = x.order.as_ref();
    let lhs = Integer::from(&y.n * &y.n) % p;
    let x2 = Integer::from(&x.n * &x.n) % p;
    let x3 = Integer::from(x2 * &x.n) % p;
    let rhs = (x3 + 7u32) % p;
    if lhs != rhs { return Err(Error::NotOnCurve); }
    Ok(Point::Coord { x: x.clone(), y: y.clone() })
  }
}

impl PartialEq for Point {
  fn eq(&self, other: &Self) -> bool {
    match (self, other) {
      (Point::AtInfinity, Point::AtInfinity) => true,
      (Point::AtInfinity, _) | (_, Point::AtInfinity) => false,
      (Point::Coord { x: x1, y: y1 }, Point::Coord { x: x2, y: y2 }) => x1 == x2 && y1 == y2,
    }
  }
}

impl Eq for Point {}

fn add(lhs: &Point, rhs: &Point) -> Point {
  match (lhs, rhs) {
    (Point::AtInfinity, _) => rhs.clone(),
    (_, Point::AtInfinity) => lhs.clone(),
    (Point::Coord { x: x1, y: y1 }, Point::Coord { x: x2, y: y2 }) if x1 == x2 && y1 != y2 => {
      Point::AtInfinity
    }
    (Point::Coord { x: x1, y: y1 }, Point::Coord { x: x2, y: y2 }) if x1 == x2 && y1 == y2 => {
      if y1.is_zero() {
        return Point::AtInfinity;
      }
      let x1_sq = x1.sq();
      let denom = y1.clone() + y1.clone();
      let m = match denom.inv() {
        Ok(inv) => (x1_sq.clone() + x1_sq.clone() + x1_sq) * inv,
        Err(_) => return Point::AtInfinity,
      };
      let p3x = m.sq() - x1.clone() - x1.clone();
      let p3y = m * (x1.clone() - p3x.clone()) - y1.clone();
      Point::Coord { x: p3x, y: p3y }
    }
    (Point::Coord { x: x1, y: y1 }, Point::Coord { x: x2, y: y2 }) => {
      let denom = x2.clone() - x1.clone();
      let m = match denom.inv() {
        Ok(inv) => (y2.clone() - y1.clone()) * inv,
        Err(_) => return Point::AtInfinity,
      };
      let p3x = m.sq() - x1.clone() - x2.clone();
      let p3y = -(m * (p3x.clone() - x1.clone()) + y1.clone());
      Point::Coord { x: p3x, y: p3y }
    }
  }
}

fn mul(pt: &Point, scalar: &Scalar) -> Point {
  let mut scalar = scalar.clone();
  let mut res = Point::AtInfinity;
  let mut pt_pow_n = pt.clone();

  while !scalar.is_zero() {
    if scalar.n.get_bit(0) {
      res = add(&res, &pt_pow_n);
    }
    pt_pow_n = add(&pt_pow_n, &pt_pow_n);
    scalar.n >>= 1u32;
  }
  res
}

impl Add for Point {
  type Output = Point;
  fn add(self, rhs: Point) -> Point { add(&self, &rhs) }
}

impl Add<&Point> for Point {
  type Output = Point;
  fn add(self, rhs: &Point) -> Point { add(&self, rhs) }
}

impl Add<Point> for &Point {
  type Output = Point;
  fn add(self, rhs: Point) -> Point { add(self, &rhs) }
}

impl Add<&Point> for &Point {
  type Output = Point;
  fn add(self, rhs: &Point) -> Point { add(self, rhs) }
}

impl Mul<Scalar> for Point {
  type Output = Point;
  fn mul(self, rhs: Scalar) -> Point { mul(&self, &rhs) }
}

impl Mul<&Scalar> for Point {
  type Output = Point;
  fn mul(self, rhs: &Scalar) -> Point { mul(&self, rhs) }
}

impl Mul<Scalar> for &Point {
  type Output = Point;
  fn mul(self, rhs: Scalar) -> Point { mul(self, &rhs) }
}

impl Mul<&Scalar> for &Point {
  type Output = Point;
  fn mul(self, rhs: &Scalar) -> Point { mul(self, rhs) }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::cryptography::secp256k1::Secp256k1;

  fn pt(x: &[u8], y: &[u8]) -> Point {
    let f = Secp256k1::base_field();
    let x = Integer::from(Integer::parse_radix(x, 16).unwrap());
    let y = Integer::from(Integer::parse_radix(y, 16).unwrap());
    Point::new(&f.element(&x), &f.element(&y)).unwrap()
  }

  fn g_multiples() -> Vec<Point> {
    vec![
      pt(b"79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798",
         b"483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8"),
      pt(b"C6047F9441ED7D6D3045406E95C07CD85C778E4B8CEF3CA7ABAC09B95C709EE5",
         b"1AE168FEA63DC339A3C58419466CEAEEF7F632653266D0E1236431A950CFE52A"),
      pt(b"F9308A019258C31049344F85F89D5229B531C845836F99B08601F113BCE036F9",
         b"388F7B0F632DE8140FE337E62A37F3566500A99934C2231B6CB9FD7584B8E672"),
      pt(b"E493DBF1C10D80F3581E4904930B1404CC6C13900EE0758474FA94ABE8C4CD13",
         b"51ED993EA0D455B75642E2098EA51448D967AE33BFBDFE40CFE97BDC47739922"),
      pt(b"2F8BDE4D1A07209355B4A7250A5C5128E88B84BDDC619AB7CBA8D569B240EFE4",
         b"D8AC222636E5E3D6D4DBA9DDA6C9C426F788271BAB0D6840DCA87D3AA6AC62D6"),
    ]
  }

  #[test]
  fn identity_left() {
    assert!(Point::AtInfinity + Secp256k1::g() == Secp256k1::g());
  }

  #[test]
  fn identity_right() {
    assert!(Secp256k1::g() + Point::AtInfinity == Secp256k1::g());
  }

  #[test]
  fn add_inverse_is_infinity() {
    if let Point::Coord { x, y } = Secp256k1::g() {
      assert!((Secp256k1::g() + Point::Coord { x, y: -y }).is_at_infinity());
    }
  }

  #[test]
  fn double_g() {
    let gs = g_multiples();
    assert!(&gs[0] + &gs[0] == gs[1]);
  }

  #[test]
  fn add_different_points() {
    let gs = g_multiples();
    assert!(&gs[0] + &gs[1] == gs[2]);
    assert!(&gs[1] + &gs[1] == gs[3]);
    assert!(&gs[0] + &gs[2] == gs[3]);
    assert!(&gs[1] + &gs[2] == gs[4]);
  }

  #[test]
  fn scalar_mul_matches_addition() {
    let f_n = Secp256k1::scalar_group();
    let gs = g_multiples();
    for (i, expected) in gs.iter().enumerate() {
      let n = f_n.element(&Integer::from(i as u64 + 1));
      assert!(Secp256k1::g() * n == *expected);
    }
  }

  #[test]
  fn scalar_mul_gen_pubkey() {
    let f_n = Secp256k1::scalar_group();
    let cases: &[(&[u8; 64], &[u8; 64], &[u8; 64])] = &[
      (b"AA5E28D6A97A2479A65527F7290311A3624D4CC0FA1578598EE3C2613BF99522",
       b"34F9460F0E4F08393D192B3C5133A6BA099AA0AD9FD54EBCCFACDFA239FF49C6",
       b"0B71EA9BD730FD8923F6D25A7A91E7DD7728A960686CB5A901BB419E0F2CA232"),
      (b"7E2B897B8CEBC6361663AD410835639826D590F393D90A9538881735256DFAE3",
       b"D74BF844B0862475103D96A611CF2D898447E288D34B360BC885CB8CE7C00575",
       b"131C670D414C4546B88AC3FF664611B1C38CEB1C21D76369D7A7A0969D61D97D"),
      (b"6461E6DF0FE7DFD05329F41BF771B86578143D4DD1F7866FB4CA7E97C5FA945D",
       b"E8AECC370AEDD953483719A116711963CE201AC3EB21D3F3257BB48668C6A72F",
       b"C25CAF2F0EBA1DDB2F0F3F47866299EF907867B7D27E95B3873BF98397B24EE1"),
    ];
    for (k, x, y) in cases {
      let k = f_n.element(&Integer::from(Integer::parse_radix(*k, 16).unwrap()));
      let expected = pt(*x, *y);
      assert!(Secp256k1::g() * k == expected);
    }
  }
}
