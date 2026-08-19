use super::script_pubkey::ScriptPubkey;
use serde::ser::SerializeStruct;

#[derive(Debug, Clone)]
pub struct TxOut {
  pub value: u64,
  pub script_pubkey: ScriptPubkey,
}

impl TxOut {
  pub fn new(value: u64, script_pubkey: &ScriptPubkey) -> Self {
    TxOut { value, script_pubkey: script_pubkey.clone() }
  }
}

impl serde::Serialize for TxOut {
  fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
    let mut st = s.serialize_struct("TxOut", 2)?;
    st.serialize_field("value", &self.value)?;
    st.serialize_field("script_pubkey", &self.script_pubkey)?;
    st.end()
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::cryptography::secp256k1::Secp256k1;
  use crate::tx::wire::WireSerializer;

  fn script() -> ScriptPubkey { ScriptPubkey::P2PKH(Secp256k1::g()) }

  fn wire(out: &TxOut) -> Vec<u8> {
    let mut s = WireSerializer::new();
    serde::Serialize::serialize(out, &mut s).unwrap();
    s.buf
  }

  #[test]
  fn new_stores_value_and_script() {
    let out = TxOut::new(50_000, &script());
    assert_eq!(out.value, 50_000);
    assert!(matches!(out.script_pubkey, ScriptPubkey::P2PKH(_)));
  }

  #[test]
  fn wire_is_34_bytes() {
    // 8 value + 1 varint + 25 script
    assert_eq!(wire(&TxOut::new(50_000, &script())).len(), 34);
  }

  #[test]
  fn wire_exact_bytes() {
    // value 90000 + P2PKH script for G
    let expected = hex::decode(
      "905f0100000000001976a914751e76e8199196d454941c45d1b3a323f1433bd688ac"
    ).unwrap();
    assert_eq!(wire(&TxOut::new(90_000, &script())), expected);
  }
}
