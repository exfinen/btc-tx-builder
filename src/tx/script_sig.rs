use crate::cryptography::{ecdsa::Signature, field::Scalar, point::Point};
use serde::ser::SerializeSeq;
use std::fmt;

#[derive(Debug, thiserror::Error)]
pub enum Error {
  #[error("cannot use point at infinity in scriptSig")]
  PointAtInfinity,
}

#[derive(Clone)]
pub enum ScriptSig {
  P2PKH(Signature, Point),
}

impl fmt::Debug for ScriptSig {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    let mut s = super::wire::WireSerializer::new();
    match serde::Serialize::serialize(self, &mut s) {
      Ok(()) => write!(f, "{}", hex::encode(s.buf)),
      Err(e) => write!(f, "ScriptSig::Error({})", e),
    }
  }
}

fn p2pkh_bytes(sig: &Signature, pubkey: &Point) -> Result<Vec<u8>, Error> {
  let mut der = der_encode(sig);
  der.push(0x01); // SIGHASH_ALL
  let sec = pubkey.to_compressed_sec().ok_or(Error::PointAtInfinity)?;
  let mut out = Vec::new();
  out.push(der.len() as u8);
  out.extend_from_slice(&der);
  out.push(33u8);
  out.extend_from_slice(&sec);
  Ok(out)
}

impl serde::Serialize for ScriptSig {
  fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
    match self {
      ScriptSig::P2PKH(sig, pubkey) => {
        let bytes = p2pkh_bytes(sig, pubkey).map_err(serde::ser::Error::custom)?;
        let mut seq = s.serialize_seq(Some(bytes.len()))?;
        for b in &bytes { seq.serialize_element(b)?; }
        seq.end()
      }
    }
  }
}

fn der_encode(sig: &Signature) -> Vec<u8> {
  let r = int_bytes(&sig.r);
  let s = int_bytes(&sig.s);
  let mut der = Vec::new();
  der.push(0x30);
  der.push((2 + r.len() + 2 + s.len()) as u8);
  der.push(0x02);
  der.push(r.len() as u8);
  der.extend_from_slice(&r);
  der.push(0x02);
  der.push(s.len() as u8);
  der.extend_from_slice(&s);
  der
}

fn int_bytes(scalar: &Scalar) -> Vec<u8> {
  let mut bytes = scalar.n.to_digits::<u8>(rug::integer::Order::Msf);
  if bytes.first().map_or(false, |b| b & 0x80 != 0) {
    bytes.insert(0, 0x00);
  }
  bytes
}
