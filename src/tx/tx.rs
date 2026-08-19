use super::{tx_in::TxIn, tx_out::TxOut, wire::WireSerializer};
use crate::cryptography::sha256::sha256;
use serde::ser::SerializeStruct;

#[derive(Debug, thiserror::Error)]
pub enum Error {
  #[error("wire serialization failed: {0}")]
  Wire(#[from] super::wire::Error),
}

#[derive(Debug, Clone)]
pub struct Transaction {
  pub version: u32,
  pub inputs: Vec<TxIn>,
  pub outputs: Vec<TxOut>,
  pub locktime: u32,
}

impl serde::Serialize for Transaction {
  fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
    let mut st = s.serialize_struct("Transaction", 4)?;
    st.serialize_field("version", &self.version)?;
    st.serialize_field("inputs", &self.inputs)?;
    st.serialize_field("outputs", &self.outputs)?;
    st.serialize_field("locktime", &self.locktime)?;
    st.end()
  }
}

impl Transaction {
  pub fn serialize(&self) -> Result<Vec<u8>, Error> {
    let mut s = WireSerializer::new();
    serde::Serialize::serialize(self, &mut s)?;
    Ok(s.buf)
  }

  pub fn txid(&self) -> Result<[u8; 32], Error> {
    let raw = self.serialize()?;
    Ok(sha256(&sha256(&raw)))
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use super::super::{out_point::OutPoint, script_pubkey::ScriptPubkey, tx_in::TxIn, tx_out::TxOut};
  use crate::cryptography::secp256k1::Secp256k1;

  fn unsigned_tx() -> Transaction {
    Transaction {
      version: 1,
      inputs: vec![TxIn {
        prev_out: OutPoint { txid: [0xaau8; 32], vout: 0 },
        script_sig: None,
        sequence: 0xffffffff,
      }],
      outputs: vec![TxOut {
        value: 90_000,
        script_pubkey: ScriptPubkey::P2PKH(Secp256k1::g()),
      }],
      locktime: 0,
    }
  }

  #[test]
  fn unsigned_tx_wire_exact() {
    // version(4) + varint(1) + outpoint(36) + varint(0) + seq(4) + varint(1) + value(8) + script(26) + locktime(4)
    let expected = hex::decode(concat!(
      "01000000",                                                               // version
      "01",                                                                     // 1 input
      "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",       // txid
      "00000000",                                                               // vout
      "00",                                                                     // empty scriptSig
      "ffffffff",                                                               // sequence
      "01",                                                                     // 1 output
      "905f010000000000",                                                       // value 90000 LE
      "1976a914751e76e8199196d454941c45d1b3a323f1433bd688ac",                  // scriptPubKey
      "00000000",                                                               // locktime
    )).unwrap();
    assert_eq!(unsigned_tx().serialize().unwrap(), expected);
  }

  #[test]
  fn version_is_le() {
    let mut tx = unsigned_tx();
    tx.version = 0x01020304;
    let raw = tx.serialize().unwrap();
    assert_eq!(&raw[..4], &[0x04, 0x03, 0x02, 0x01]);
  }

  #[test]
  fn locktime_is_le() {
    let mut tx = unsigned_tx();
    tx.locktime = 0x01020304;
    let raw = tx.serialize().unwrap();
    assert_eq!(&raw[raw.len()-4..], &[0x04, 0x03, 0x02, 0x01]);
  }
}
