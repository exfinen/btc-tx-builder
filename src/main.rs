mod cryptography;
mod signer;
mod tx;

use clap::{Parser, Subcommand};
use cryptography::{base58check, hash160::hash160, secp256k1::Secp256k1};
use tx::{ScriptPubkey, TxBuilder, Utxo};

#[derive(Debug, thiserror::Error)]
enum Error {
  #[error("invalid txid: {0}")]
  InvalidTxid(#[from] hex::FromHexError),

  #[error("txid must be 32 bytes (64 hex chars)")]
  TxidWrongLength,

  #[error("invalid private key: {0}")]
  InvalidPrivkey(#[from] cryptography::field::Error),

  #[error("signing failed: {0}")]
  Sign(#[from] signer::Error),

  #[error("serialization failed: {0}")]
  Serialize(#[from] tx::tx::Error),

  #[error("insufficient funds: input {0} < amount {1} + fee {2}")]
  InsufficientFunds(u64, u64, u64),

  #[error("{0}")]
  Script(#[from] tx::script_pubkey::Error),

  #[error("failed to generate random bytes: {0}")]
  Rand(getrandom::Error),

  #[error("private key produced point at infinity")]
  PointAtInfinity,
}

#[derive(Parser)]
#[command(about = "Bitcoin testnet< P2PKH transaction builder")]
struct Cli {
  #[command(subcommand)]
  command: Command,
}

#[derive(Subcommand)]
enum Command {
  #[command(about = "Build and sign a transaction")]
  Build(BuildArgs),
  #[command(about = "Generate a private key and its testnet address")]
  GenPrivkeyAndAddress,
}

#[derive(Parser)]
struct BuildArgs {
  #[arg(long, value_name = "Hex")]
  txid: String,

  #[arg(long)]
  vout: u32,

  #[arg(long, value_name = "Satoshis")]
  utxo_value: u64,

  #[arg(long, value_name = "Address", help = "Recipient Bitcoin address (P2PKH)")]
  to: String,

  #[arg(long, value_name = "Satoshis")]
  send_value: u64,

  #[arg(long, value_name = "Satoshis")]
  fee: u64,

  #[arg(long, value_name = "Hex")]
  priv_key: String,

  #[arg(long, default_value_t = 1)]
  version: u32,

  #[arg(long, default_value_t = 0)]
  locktime: u32,
}


fn main() -> Result<(), Error> {
  let cli = Cli::parse();

  match cli.command {
    Command::GenPrivkeyAndAddress => {
      let mut bytes = [0u8; 32];
      getrandom::getrandom(&mut bytes).map_err(Error::Rand)?;
      let priv_key = Secp256k1::scalar_group().scalar_from_hex(&hex::encode(bytes))?;
      let pub_key = Secp256k1::g() * &priv_key;
      let sec = pub_key.to_compressed_sec().ok_or(Error::PointAtInfinity)?;
      let h = hash160(&sec);
      let mut payload = vec![0x6fu8]; // testnet P2PKH version byte
      payload.extend_from_slice(&h);
      println!("priv_key: {}", hex::encode(bytes));
      println!("address:  {}", base58check::encode(&payload));
    }

    Command::Build(args) => {
      let txid_bytes = hex::decode(&args.txid)?;
      let mut txid: [u8; 32] = txid_bytes.try_into().map_err(|_| Error::TxidWrongLength)?;
      txid.reverse(); // explorers show display order (reversed); wire format needs internal order

      let priv_key = Secp256k1::scalar_group().scalar_from_hex(&args.priv_key)?;
      let pub_key = Secp256k1::g() * &priv_key;
      let in_script_pubkey = ScriptPubkey::P2PKH(pub_key);
      let out_script_pubkey = ScriptPubkey::from_address(&args.to)?;

      let utxo = Utxo { txid, vout: args.vout, value: args.utxo_value, script_pubkey: in_script_pubkey };

      let spend = args.send_value + args.fee;
      if spend > utxo.value {
        return Err(Error::InsufficientFunds(utxo.value, args.send_value, args.fee));
      }
      let change = utxo.value - spend;

      let mut builder = TxBuilder::new()
        .version(args.version)
        .locktime(args.locktime)
        .add_input(utxo.clone())
        .add_output(args.send_value, &out_script_pubkey);

      if change > 0 {
        builder = builder.add_output(change, &utxo.script_pubkey);
      }
      let unsigned_tx = builder.build();

      let signed_tx = signer::sign(&unsigned_tx, &priv_key, &utxo)?;
      let serialized_tx = signed_tx.serialize()?;
      let mut txid = signed_tx.txid()?;
      txid.reverse(); // convert internal order → display order (what explorers show)

      println!("txid: {}", hex::encode(txid));
      println!("tx:   {}", hex::encode(&serialized_tx));
    }
  }

  Ok(())
}
