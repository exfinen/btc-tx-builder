use super::{ripemd160::ripemd160, sha256::sha256};

pub fn hash160(data: &[u8]) -> [u8; 20] {
  ripemd160(&sha256(data))
}
