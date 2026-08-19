use crate::cryptography::{base58check, hash160::hash160, point::Point};
use serde::ser::SerializeSeq;
use std::fmt;

#[derive(Debug, thiserror::Error)]
pub enum Error {
  #[error("cannot serialize point at infinity")]
  PointAtInfinity,

  #[error("invalid address: {0}")]
  InvalidAddress(String),
}

#[derive(Clone)]
pub enum ScriptPubkey {
  P2PKH(Point),
  P2PKHHash([u8; 20]),
}

impl fmt::Debug for ScriptPubkey {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    let mut s = super::wire::WireSerializer::new();
    match serde::Serialize::serialize(self, &mut s) {
      Ok(()) => write!(f, "{}", hex::encode(s.buf)),
      Err(e) => write!(f, "ScriptPubkey::Error({})", e),
    }
  }
}

pub fn pubkey_hash(point: &Point) -> Result<[u8; 20], Error> {
  let sec = point.to_compressed_sec().ok_or(Error::PointAtInfinity)?;
  Ok(hash160(&sec))
}

fn p2pkh_script(hash: &[u8; 20]) -> Vec<u8> {
  let mut s = Vec::with_capacity(25);
  s.push(0x76); // OP_DUP
  s.push(0xa9); // OP_HASH160
  s.push(0x14); // push 20 bytes
  s.extend_from_slice(hash);
  s.push(0x88); // OP_EQUALVERIFY
  s.push(0xac); // OP_CHECKSIG
  s
}

fn p2pkh_bytes(point: &Point) -> Result<Vec<u8>, Error> {
  Ok(p2pkh_script(&pubkey_hash(point)?))
}

impl ScriptPubkey {
  pub fn from_address(addr: &str) -> Result<Self, Error> {
    let payload = base58check::decode(addr).map_err(Error::InvalidAddress)?;
    if payload.len() != 21 {
      return Err(Error::InvalidAddress(format!("expected 21-byte payload, got {}", payload.len())));
    }
    if payload[0] != 0x6f {
      return Err(Error::InvalidAddress("only testnet P2PKH addresses supported (version 0x6f)".into()));
    }
    let mut hash = [0u8; 20];
    hash.copy_from_slice(&payload[1..]);
    Ok(ScriptPubkey::P2PKHHash(hash))
  }
}

impl serde::Serialize for ScriptPubkey {
  fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
    let bytes = match self {
      ScriptPubkey::P2PKH(point) => p2pkh_bytes(point).map_err(serde::ser::Error::custom)?,
      ScriptPubkey::P2PKHHash(hash) => p2pkh_script(hash),
    };
    let mut seq = s.serialize_seq(Some(bytes.len()))?;
    for b in &bytes { seq.serialize_element(b)?; }
    seq.end()
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::cryptography::secp256k1::Secp256k1;
  use crate::tx::wire::WireSerializer;

  fn g_script() -> ScriptPubkey { ScriptPubkey::P2PKH(Secp256k1::g()) }

  fn wire(script: &ScriptPubkey) -> Vec<u8> {
    let mut s = WireSerializer::new();
    serde::Serialize::serialize(script, &mut s).unwrap();
    s.buf
  }

  #[test]
  fn pubkey_hash_known_value() {
    let h = pubkey_hash(&Secp256k1::g()).unwrap();
    assert_eq!(hex::encode(h), "751e76e8199196d454941c45d1b3a323f1433bd6");
  }

  #[test]
  fn pubkey_hash_infinity_is_err() {
    assert!(pubkey_hash(&Point::AtInfinity).is_err());
  }

  #[test]
  fn p2pkh_wire_exact_bytes() {
    // varint(25) + OP_DUP + OP_HASH160 + push20 + hash160(G) + OP_EQUALVERIFY + OP_CHECKSIG
    let expected = hex::decode(
      "1976a914751e76e8199196d454941c45d1b3a323f1433bd688ac"
    ).unwrap();
    assert_eq!(wire(&g_script()), expected);
  }

  #[test]
  fn p2pkh_wire_is_26_bytes() {
    assert_eq!(wire(&g_script()).len(), 26); // 1 varint + 25 script
  }
}
