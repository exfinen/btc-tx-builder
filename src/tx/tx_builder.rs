use super::{script_pubkey::ScriptPubkey, tx::Transaction, tx_in::TxIn, tx_out::TxOut, utxo::Utxo};

pub struct TxBuilder {
  version: u32,
  inputs: Vec<TxIn>,
  outputs: Vec<TxOut>,
  locktime: u32,
}

impl TxBuilder {
  pub fn new() -> Self {
    TxBuilder { version: 1, inputs: Vec::new(), outputs: Vec::new(), locktime: 0 }
  }

  pub fn version(mut self, version: u32) -> Self {
    self.version = version;
    self
  }

  pub fn add_input(mut self, utxo: Utxo) -> Self {
    self.inputs.push(TxIn::new(utxo));
    self
  }

  pub fn add_output(mut self, value: u64, script: &ScriptPubkey) -> Self {
    self.outputs.push(TxOut::new(value, script));
    self
  }

  pub fn locktime(mut self, locktime: u32) -> Self {
    self.locktime = locktime;
    self
  }

  pub fn build(self) -> Transaction {
    Transaction {
      version: self.version,
      inputs: self.inputs,
      outputs: self.outputs,
      locktime: self.locktime,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::cryptography::secp256k1::Secp256k1;

  fn utxo() -> Utxo {
    Utxo { txid: [0xabu8; 32], vout: 0, value: 100_000, script_pubkey: script() }
  }

  fn script() -> ScriptPubkey { ScriptPubkey::P2PKH(Secp256k1::g()) }

  #[test]
  fn build_defaults() {
    let tx = TxBuilder::new().build();
    assert_eq!(tx.version, 1);
    assert_eq!(tx.locktime, 0);
    assert!(tx.inputs.is_empty());
    assert!(tx.outputs.is_empty());
  }

  #[test]
  fn build_p2pkh_wire_format() {
    let tx = TxBuilder::new()
      .add_input(utxo())
      .add_output(99_000, &script())
      .build();
    let raw = tx.serialize().unwrap();
    // version(4) + varint(1 input) + input(41) + varint(1 output) + output(34) + locktime(4)
    assert_eq!(&raw[..4], 1u32.to_le_bytes()); // version=1
    assert_eq!(raw[4], 1); // 1 input
    assert_eq!(raw[4 + 1 + 41], 1); // 1 output
    assert_eq!(&raw[raw.len()-4..], 0u32.to_le_bytes()); // locktime=0
  }

  #[test]
  fn version_and_locktime() {
    let tx = TxBuilder::new().version(2).locktime(500_000).build();
    let raw = tx.serialize().unwrap();
    assert_eq!(&raw[..4], 2u32.to_le_bytes());
    assert_eq!(&raw[raw.len()-4..], 500_000u32.to_le_bytes());
  }

  #[test]
  fn multiple_inputs_and_outputs() {
    let s = script();
    let tx = TxBuilder::new()
      .add_input(utxo())
      .add_input(Utxo { txid: [0x01u8; 32], vout: 1, value: 50_000, script_pubkey: script() })
      .add_output(40_000, &s)
      .add_output(80_000, &s)
      .build();
    let raw = tx.serialize().unwrap();
    assert_eq!(raw[4], 2); // 2 inputs
    let two_inputs_offset = 4 + 1 + 41 + 41;
    assert_eq!(raw[two_inputs_offset], 2); // 2 outputs
  }
}
