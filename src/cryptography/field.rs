use rug::Integer;
use std::{
  fmt,
  ops::{Add, Mul, Neg, Sub},
  rc::Rc,
};

#[derive(Debug, Clone, thiserror::Error)]
pub enum Error {
  #[error("Cannot compute inverse of zero")]
  ZeroInverse,

  #[error("invalid hex: {0}")]
  InvalidHex(String),

  #[error("expected 32 bytes, got {0}")]
  InvalidLength(usize),
}

#[derive(Clone)]
pub struct Scalar {
  pub order: Rc<Integer>,
  pub n: Integer,
}

impl Scalar {
  fn new(order: &Rc<Integer>, n: &Integer) -> Self {
    let order = order.clone();
    let n = if n >= order.as_ref() {
      Integer::from(n % order.as_ref())
    } else {
      n.clone()
    };
    Scalar { order, n }
  }

  pub fn rand(field: &Field) -> Scalar {
    let order = field.order.as_ref();
    let bytes = (order.significant_bits() as usize + 7) / 8;
    let mut buf = vec![0u8; bytes];
    loop {
      // unwrap: fails only if OS can't provide entropy (early boot, restricted sandbox)
      getrandom::getrandom(&mut buf).unwrap();
      let x = Integer::from_digits(&buf, rug::integer::Order::Msf);
      if x != 0 && &x < order {
        return Scalar { order: field.order.clone(), n: x };
      }
    }
  }

  pub fn is_zero(&self) -> bool {
    self.n == 0
  }

  pub fn sq(&self) -> Scalar {
    let n = Integer::from(&self.n * &self.n) % self.order.as_ref();
    Scalar { order: self.order.clone(), n }
  }

  pub fn inv(&self) -> Result<Scalar, Error> {
    if self.is_zero() {
      return Err(Error::ZeroInverse);
    }
    self.n.clone().invert(self.order.as_ref())
      .map(|n| Scalar { order: self.order.clone(), n })
      .map_err(|_| Error::ZeroInverse)
  }

  fn plus(&self, rhs: &Integer) -> Scalar {
    let rhs = Integer::from(rhs % self.order.as_ref());
    let mut n = self.n.clone() + &rhs;
    if n >= *self.order.as_ref() {
      n -= self.order.as_ref();
    }
    Scalar { order: self.order.clone(), n }
  }

  fn minus(&self, rhs: &Integer) -> Scalar {
    let rhs = Integer::from(rhs % self.order.as_ref());
    let order = self.order.clone();
    let n = if self.n < rhs {
      Integer::from(Integer::from(order.as_ref() - &rhs) + &self.n)
    } else {
      self.n.clone() - &rhs
    };
    Scalar { order, n }
  }

  fn times(&self, rhs: &Integer) -> Scalar {
    let rhs = Integer::from(rhs % self.order.as_ref());
    let n = Integer::from(&self.n * &rhs) % self.order.as_ref();
    Scalar { order: self.order.clone(), n }
  }
}

impl fmt::Debug for Scalar {
  fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
    write!(fmt, "{:?}", self.n)
  }
}

pub trait ScalarInput {
  fn as_integer(&self) -> &Integer;
}

impl ScalarInput for Integer {
  fn as_integer(&self) -> &Integer { self }
}

impl ScalarInput for Scalar {
  fn as_integer(&self) -> &Integer { &self.n }
}

impl PartialEq for Scalar {
  fn eq(&self, other: &Scalar) -> bool { self.n == other.n }
}

impl Eq for Scalar {}

impl Add for Scalar {
  type Output = Scalar;
  fn add(self, rhs: Scalar) -> Scalar { self.plus(&rhs.n) }
}

impl Add<&Scalar> for Scalar {
  type Output = Scalar;
  fn add(self, rhs: &Scalar) -> Scalar { self.plus(&rhs.n) }
}

impl Add<Scalar> for &Scalar {
  type Output = Scalar;
  fn add(self, rhs: Scalar) -> Scalar { self.plus(&rhs.n) }
}

impl Add<&Scalar> for &Scalar {
  type Output = Scalar;
  fn add(self, rhs: &Scalar) -> Scalar { self.plus(&rhs.n) }
}

impl Sub for Scalar {
  type Output = Scalar;
  fn sub(self, rhs: Scalar) -> Scalar { self.minus(&rhs.n) }
}

impl Sub<&Scalar> for Scalar {
  type Output = Scalar;
  fn sub(self, rhs: &Scalar) -> Scalar { self.minus(&rhs.n) }
}

impl Sub<Scalar> for &Scalar {
  type Output = Scalar;
  fn sub(self, rhs: Scalar) -> Scalar { self.minus(&rhs.n) }
}

impl Sub<&Scalar> for &Scalar {
  type Output = Scalar;
  fn sub(self, rhs: &Scalar) -> Scalar { self.minus(&rhs.n) }
}

impl Mul for Scalar {
  type Output = Scalar;
  fn mul(self, rhs: Scalar) -> Scalar { self.times(&rhs.n) }
}

impl Mul<&Scalar> for Scalar {
  type Output = Scalar;
  fn mul(self, rhs: &Scalar) -> Scalar { self.times(&rhs.n) }
}

impl Mul<Scalar> for &Scalar {
  type Output = Scalar;
  fn mul(self, rhs: Scalar) -> Scalar { self.times(&rhs.n) }
}

impl Mul<&Scalar> for &Scalar {
  type Output = Scalar;
  fn mul(self, rhs: &Scalar) -> Scalar { self.times(&rhs.n) }
}

impl Neg for Scalar {
  type Output = Scalar;
  fn neg(self) -> Scalar {
    if self.is_zero() {
      self
    } else {
      let n = Integer::from(self.order.as_ref() - &self.n);
      Scalar { order: self.order.clone(), n }
    }
  }
}

#[derive(Debug, Clone)]
pub struct Field {
  order: Rc<Integer>,
}

impl Field {
  pub fn new(order: &Integer) -> Self {
    Field { order: Rc::new(order.clone()) }
  }

  pub fn order(&self) -> &Integer {
    &self.order
  }

  pub fn element(&self, x: &impl ScalarInput) -> Scalar {
    Scalar::new(&self.order, x.as_integer())
  }

  pub fn scalar_from_hex(&self, s: &str) -> Result<Scalar, Error> {
    let bytes = hex::decode(s).map_err(|e| Error::InvalidHex(e.to_string()))?;
    if bytes.len() != 32 { return Err(Error::InvalidLength(bytes.len())); }
    Ok(self.element(&Integer::from_digits(&bytes, rug::integer::Order::Msf)))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn field_order() -> Rc<Integer> {
    Rc::new(Integer::from(7))
  }

  fn fe(v: u32) -> Scalar {
    Scalar::new(&field_order(), &Integer::from(v))
  }

  fn field_7() -> Field {
    Field::new(&Integer::from(7))
  }

  #[test]
  fn add_wraps() {
    assert_eq!(fe(5) + fe(4), fe(2));
  }

  #[test]
  fn sub_wraps() {
    assert_eq!(fe(1) - fe(3), fe(5));
  }

  #[test]
  fn mul_reduces() {
    assert_eq!(fe(3) * fe(4), fe(5));
  }

  #[test]
  fn inv_correct() {
    let a = fe(3);
    assert_eq!(a.clone() * a.inv().unwrap(), fe(1));
  }

  #[test]
  fn neg_correct() {
    let a = fe(3);
    assert!((a.clone() + (-a)).is_zero());
  }

  #[test]
  fn sq_correct() {
    assert_eq!(fe(3).sq(), fe(2));
  }

  #[test]
  fn new_stores_order() {
    assert_eq!(field_7().order(), &Integer::from(7));
  }

  #[test]
  fn elem_reduces_mod_order() {
    let e = field_7().element(&Integer::from(10));
    assert_eq!(e.n, Integer::from(3));
  }

  #[test]
  fn elem_within_order_unchanged() {
    let e = field_7().element(&Integer::from(5));
    assert_eq!(e.n, Integer::from(5));
  }

  #[test]
  fn elem_references_same_order_rc() {
    let f = field_7();
    let e = f.element(&Integer::from(3));
    assert_eq!(e.order.as_ref(), f.order());
  }

  #[test]
  fn rand_in_range() {
    let f = field_7();
    for _ in 0..100 {
      let e = Scalar::rand(&f);
      assert!(e.n > 0);
      assert!(e.n < Integer::from(7));
    }
  }

  #[test]
  fn clone_shares_order_rc() {
    let f = field_7();
    let f2 = f.clone();
    assert_eq!(f.order(), f2.order());
    assert!(Rc::ptr_eq(&f.order, &f2.order));
  }
}
