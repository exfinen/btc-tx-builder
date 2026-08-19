# btc-tx-builder

Bitcoin testnet P2PKH transaction builder written in Rust. Builds and signs transactions from scratch — no external Bitcoin libraries.

## Build

```bash
cargo build --release
```

## Commands

### Generate a keypair

```bash
btc-tx-builder gen-privkey-and-address
```

Output:
```
priv_key: <64-hex-char private key>
address:  <testnet P2PKH address>
```

### Build and sign a transaction

```bash
btc-tx-builder build \
  --txid <hex>          # txid of the UTXO being spent
  --vout <n>            # output index of the UTXO
  --utxo-value <sats>   # value of the UTXO in satoshis
  --to <address>        # recipient testnet P2PKH address
  --send-value <sats>   # amount to send in satoshis
  --fee <sats>          # miner fee in satoshis
  --priv-key <hex>      # private key of the UTXO owner
```

Optional:
```
  --version <n>         # transaction version (default: 1)
  --locktime <n>        # locktime (default: 0)
```

Output:
```
txid: <hex>
tx:   <raw hex>
```

The raw hex can be broadcast at [mempool.space/testnet](https://mempool.space/testnet/tx/push).

## How it works

- Fee is implicit: `utxo_value - send_value - fee` goes back to sender as change
- Change output is added automatically when `utxo_value > send_value + fee`
- Only testnet P2PKH addresses supported (version byte `0x6f`)
- ECDSA signing uses the secp256k1 curve with a cryptographically secure RNG (`getrandom`)
- Serialization follows the Bitcoin P2PKH wire format

## Example

```bash
# Generate a keypair
btc-tx-builder gen-privkey-and-address

# Get testnet coins from a faucet, then build a tx
btc-tx-builder build \
  --txid a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2 \
  --vout 0 \
  --utxo-value 100000 \
  --to mwGtQo5MMikKL4cAz6zFHnCgRe8wN8hHQT \
  --send-value 90000 \
  --fee 1000 \
  --priv-key <your-private-key>
```
