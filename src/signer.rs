use crate::cryptography::{ecdsa, field::Scalar, secp256k1::Secp256k1, sha256::sha256};
use crate::tx::{script_pubkey::ScriptPubkey, script_sig::ScriptSig, tx::Transaction, utxo::Utxo, wire::{push_varint, WireSerializer}};
use rug::Integer;
use serde::Serialize as _;

#[derive(Debug, thiserror::Error)]
pub enum Error {
  #[error("utxo not found in transaction inputs")]
  UtxoNotFound,

  #[error("wire serialization failed: {0}")]
  Wire(#[from] crate::tx::wire::Error),
}

fn sighash_preimage(tx: &Transaction, signing_idx: usize, subscript: &ScriptPubkey) -> Result<Vec<u8>, Error> {
  let mut buf = Vec::new();

  buf.extend_from_slice(&tx.version.to_le_bytes());

  push_varint(&mut buf, tx.inputs.len() as u64);
  for (i, input) in tx.inputs.iter().enumerate() {
    buf.extend_from_slice(&input.prev_out.txid);
    buf.extend_from_slice(&input.prev_out.vout.to_le_bytes());
    if i == signing_idx {
      let mut ws = WireSerializer::new();
      subscript.serialize(&mut ws)?; // varint + script bytes
      buf.extend_from_slice(&ws.buf);
    } else {
      push_varint(&mut buf, 0);
    }
    buf.extend_from_slice(&input.sequence.to_le_bytes());
  }

  push_varint(&mut buf, tx.outputs.len() as u64);
  for output in &tx.outputs {
    buf.extend_from_slice(&output.value.to_le_bytes());
    let mut ws = WireSerializer::new();
    output.script_pubkey.serialize(&mut ws)?;
    buf.extend_from_slice(&ws.buf);
  }

  buf.extend_from_slice(&tx.locktime.to_le_bytes());
  buf.extend_from_slice(&1u32.to_le_bytes()); // SIGHASH_ALL

  Ok(buf)
}

pub fn sign(tx: &Transaction, priv_key: &Scalar, utxo: &Utxo) -> Result<Transaction, Error> {
  let idx = tx.inputs.iter().position(|inp| {
    inp.prev_out.txid == utxo.txid && inp.prev_out.vout == utxo.vout
  }).ok_or(Error::UtxoNotFound)?;

  let f_n = Secp256k1::scalar_group();
  let pub_key = Secp256k1::g() * priv_key;

  let preimage = sighash_preimage(tx, idx, &utxo.script_pubkey)?;
  let hash = sha256(&sha256(&preimage));
  let z = f_n.element(&Integer::from_digits(&hash, rug::integer::Order::Msf));
  let sig = ecdsa::sign(priv_key, &z);

  let mut inputs = tx.inputs.clone();
  inputs[idx].script_sig = Some(ScriptSig::P2PKH(sig, pub_key));

  Ok(Transaction { inputs, outputs: tx.outputs.clone(), ..*tx })
}
