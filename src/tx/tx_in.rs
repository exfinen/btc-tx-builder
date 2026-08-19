use super::{out_point::OutPoint, script_sig::ScriptSig, utxo::Utxo};
use serde::ser::SerializeStruct;

#[derive(Debug, Clone)]
pub struct TxIn {
  pub prev_out: OutPoint,
  pub script_sig: Option<ScriptSig>,
  pub sequence: u32,
}

impl TxIn {
  pub fn new(utxo: Utxo) -> Self {
    TxIn {
      prev_out: OutPoint { txid: utxo.txid, vout: utxo.vout },
      script_sig: None,
      sequence: 0xffffffff,
    }
  }
}

impl serde::Serialize for TxIn {
  fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
    let mut st = s.serialize_struct("TxIn", 3)?;
    st.serialize_field("prev_out", &self.prev_out)?;
    st.serialize_field("script_sig", &self.script_sig)?;
    st.serialize_field("sequence", &self.sequence)?;
    st.end()
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::tx::{script_pubkey::ScriptPubkey, wire::WireSerializer};

  fn utxo() -> Utxo {
    Utxo { txid: [0xabu8; 32], vout: 1, value: 100_000, script_pubkey: ScriptPubkey::P2PKH(crate::cryptography::secp256k1::Secp256k1::g()) }
  }

  fn wire(input: &TxIn) -> Vec<u8> {
    let mut s = WireSerializer::new();
    serde::Serialize::serialize(input, &mut s).unwrap();
    s.buf
  }

  #[test]
  fn new_defaults() {
    let input = TxIn::new(utxo());
    assert_eq!(input.prev_out.txid, [0xabu8; 32]);
    assert_eq!(input.prev_out.vout, 1);
    assert!(input.script_sig.is_none());
    assert_eq!(input.sequence, 0xffffffff);
  }

  #[test]
  fn wire_is_41_bytes_when_empty() {
    // 36 OutPoint + 1 varint(0) + 4 sequence
    assert_eq!(wire(&TxIn::new(utxo())).len(), 41);
  }

  #[test]
  fn wire_exact_bytes() {
    let bytes = wire(&TxIn::new(utxo()));
    // txid: 32 bytes of 0xab
    assert_eq!(&bytes[..32], &[0xabu8; 32]);
    // vout: 1 as LE
    assert_eq!(&bytes[32..36], &1u32.to_le_bytes());
    // empty scriptSig: varint(0)
    assert_eq!(bytes[36], 0x00);
    // sequence: 0xffffffff
    assert_eq!(&bytes[37..41], &0xffffffffu32.to_le_bytes());
  }
}
