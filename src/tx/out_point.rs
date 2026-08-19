#[derive(Debug, Clone)]
pub struct OutPoint {
  pub txid: [u8; 32],
  pub vout: u32,
}

impl serde::Serialize for OutPoint {
  fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
    let mut bytes = [0u8; 36];
    bytes[..32].copy_from_slice(&self.txid);
    bytes[32..].copy_from_slice(&self.vout.to_le_bytes());
    s.serialize_bytes(&bytes)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::tx::wire::WireSerializer;

  fn wire(op: &OutPoint) -> Vec<u8> {
    let mut s = WireSerializer::new();
    serde::Serialize::serialize(op, &mut s).unwrap();
    s.buf
  }

  #[test]
  fn is_exactly_36_bytes() {
    let op = OutPoint { txid: [0u8; 32], vout: 0 };
    assert_eq!(wire(&op).len(), 36);
  }

  #[test]
  fn txid_then_vout_le() {
    let op = OutPoint { txid: [0xabu8; 32], vout: 2 };
    let bytes = wire(&op);
    assert_eq!(&bytes[..32], &[0xabu8; 32]);
    assert_eq!(&bytes[32..], &2u32.to_le_bytes());
  }

  #[test]
  fn vout_endianness() {
    let op = OutPoint { txid: [0u8; 32], vout: 0x01020304 };
    let bytes = wire(&op);
    assert_eq!(&bytes[32..], &[0x04, 0x03, 0x02, 0x01]);
  }
}
