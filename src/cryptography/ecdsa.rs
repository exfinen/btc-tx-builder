use super::{field::{Field, Scalar}, point::Point, secp256k1::Secp256k1};
use rug::Integer;

#[derive(Debug, Clone)]
pub struct Signature {
  pub r: Scalar,
  pub s: Scalar,
}

pub fn sign(priv_key: &Scalar, z: &Scalar) -> Signature {
  let f_n = Secp256k1::scalar_group();
  ecdsa_sign(priv_key, z, &f_n)
}

fn ecdsa_sign(priv_key: &Scalar, z: &Scalar, f_n: &Field) -> Signature {
  loop {
    let k = Scalar::rand(f_n);
    let r_point = Secp256k1::g() * &k;
    let (r, k_inv) = match r_point {
      Point::AtInfinity => continue,
      Point::Coord { x, .. } => {
        let r = f_n.element(&x);
        if r.is_zero() { continue; }
        match k.inv() {
          Ok(inv) => (r, inv),
          Err(_) => continue,
        }
      }
    };
    let s = k_inv * (z + priv_key * &r);
    if s.is_zero() { continue; }
    let half_n = Integer::from(s.order.as_ref() / 2u32);
    // BIP 66 low-S: if s > n/2, use n-s (negation in mod-n IS subtraction from n)
    let s = if s.n > half_n { -s } else { s };
    return Signature { r, s };
  }
}
