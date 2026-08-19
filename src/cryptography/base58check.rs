use super::sha256::sha256;
use rug::Integer;

const ALPHABET: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

pub fn encode(payload: &[u8]) -> String {
  let checksum = &sha256(&sha256(payload))[..4];
  let mut data = payload.to_vec();
  data.extend_from_slice(checksum);
  let mut n = Integer::from_digits(&data, rug::integer::Order::Msf);
  let mut chars: Vec<u8> = Vec::new();
  while n > 0 {
    let rem = usize::try_from(Integer::from(&n % 58u32)).unwrap();
    n /= 58u32;
    chars.push(ALPHABET[rem]);
  }
  let leading = data.iter().take_while(|&&b| b == 0).count();
  let mut result = vec![b'1'; leading];
  result.extend(chars.iter().rev());
  String::from_utf8(result).unwrap()
}

pub fn decode(s: &str) -> Result<Vec<u8>, String> {
  let mut n = Integer::new();
  for c in s.bytes() {
    let digit = ALPHABET.iter().position(|&b| b == c)
      .ok_or_else(|| format!("invalid base58 char: {}", c as char))?;
    n *= 58u32;
    n += digit as u32;
  }
  let mut bytes = n.to_digits::<u8>(rug::integer::Order::Msf);
  let leading = s.bytes().take_while(|&b| b == b'1').count();
  let mut out = vec![0u8; leading];
  out.append(&mut bytes);
  if out.len() < 4 { return Err("too short".into()); }
  let payload = &out[..out.len() - 4];
  let checksum = &out[out.len() - 4..];
  let computed = &sha256(&sha256(payload))[..4];
  if checksum != computed { return Err("checksum mismatch".into()); }
  Ok(payload.to_vec())
}
