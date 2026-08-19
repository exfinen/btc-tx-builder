use super::script_pubkey::ScriptPubkey;

#[derive(Debug, Clone)]
pub struct Utxo {
  pub txid: [u8; 32],
  pub vout: u32,
  pub value: u64,
  pub script_pubkey: ScriptPubkey,
}
