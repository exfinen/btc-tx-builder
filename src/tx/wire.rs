use serde::{ser, Serialize};

#[derive(Debug)]
pub struct Error(String);

impl std::fmt::Display for Error {
  fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{}", self.0) }
}
impl std::error::Error for Error {}
impl ser::Error for Error {
  fn custom<T: std::fmt::Display>(msg: T) -> Self { Error(msg.to_string()) }
}

pub struct WireSerializer {
  pub buf: Vec<u8>,
}

impl WireSerializer {
  pub fn new() -> Self { WireSerializer { buf: Vec::new() } }
}

pub fn push_varint(buf: &mut Vec<u8>, n: u64) {
  match n {
    0..=0xfc => buf.push(n as u8),
    0xfd..=0xffff => { buf.push(0xfd); buf.extend_from_slice(&(n as u16).to_le_bytes()); }
    0x10000..=0xffffffff => { buf.push(0xfe); buf.extend_from_slice(&(n as u32).to_le_bytes()); }
    _ => { buf.push(0xff); buf.extend_from_slice(&n.to_le_bytes()); }
  }
}

fn unsupported<T>() -> Result<T, Error> {
  Err(Error("unsupported type for wire format".to_string()))
}

impl<'a> ser::Serializer for &'a mut WireSerializer {
  type Ok = ();
  type Error = Error;
  type SerializeSeq = Self;
  type SerializeTuple = Self;
  type SerializeTupleStruct = Self;
  type SerializeTupleVariant = ser::Impossible<(), Error>;
  type SerializeMap = Self;
  type SerializeStruct = Self;
  type SerializeStructVariant = ser::Impossible<(), Error>;

  fn serialize_u8(self, v: u8) -> Result<(), Error> { self.buf.push(v); Ok(()) }
  fn serialize_u32(self, v: u32) -> Result<(), Error> { self.buf.extend_from_slice(&v.to_le_bytes()); Ok(()) }
  fn serialize_u64(self, v: u64) -> Result<(), Error> { self.buf.extend_from_slice(&v.to_le_bytes()); Ok(()) }
  fn serialize_bytes(self, v: &[u8]) -> Result<(), Error> { self.buf.extend_from_slice(v); Ok(()) }
  fn serialize_none(self) -> Result<(), Error> { push_varint(&mut self.buf, 0); Ok(()) }
  fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<(), Error> { v.serialize(self) }
  fn serialize_unit(self) -> Result<(), Error> { Ok(()) }
  fn serialize_unit_struct(self, _: &'static str) -> Result<(), Error> { Ok(()) }
  fn serialize_newtype_struct<T: Serialize + ?Sized>(self, _: &'static str, v: &T) -> Result<(), Error> { v.serialize(self) }

  fn serialize_seq(self, len: Option<usize>) -> Result<Self, Error> {
    if let Some(n) = len { push_varint(&mut self.buf, n as u64); }
    Ok(self)
  }
  fn serialize_tuple(self, _: usize) -> Result<Self, Error> { Ok(self) }
  fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, Error> { Ok(self) }
  fn serialize_map(self, _: Option<usize>) -> Result<Self, Error> { Ok(self) }
  fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, Error> { Ok(self) }

  fn serialize_bool(self, _: bool) -> Result<(), Error> { unsupported() }
  fn serialize_i8(self, _: i8) -> Result<(), Error> { unsupported() }
  fn serialize_i16(self, _: i16) -> Result<(), Error> { unsupported() }
  fn serialize_i32(self, _: i32) -> Result<(), Error> { unsupported() }
  fn serialize_i64(self, _: i64) -> Result<(), Error> { unsupported() }
  fn serialize_u16(self, _: u16) -> Result<(), Error> { unsupported() }
  fn serialize_f32(self, _: f32) -> Result<(), Error> { unsupported() }
  fn serialize_f64(self, _: f64) -> Result<(), Error> { unsupported() }
  fn serialize_char(self, _: char) -> Result<(), Error> { unsupported() }
  fn serialize_str(self, _: &str) -> Result<(), Error> { unsupported() }
  fn serialize_unit_variant(self, _: &'static str, _: u32, _: &'static str) -> Result<(), Error> { unsupported() }
  fn serialize_newtype_variant<T: Serialize + ?Sized>(self, _: &'static str, _: u32, _: &'static str, _: &T) -> Result<(), Error> { unsupported() }
  fn serialize_tuple_variant(self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<ser::Impossible<(), Error>, Error> { unsupported() }
  fn serialize_struct_variant(self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<ser::Impossible<(), Error>, Error> { unsupported() }
}

impl<'a> ser::SerializeSeq for &'a mut WireSerializer {
  type Ok = (); type Error = Error;
  fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Error> { v.serialize(&mut **self) }
  fn end(self) -> Result<(), Error> { Ok(()) }
}

impl<'a> ser::SerializeTuple for &'a mut WireSerializer {
  type Ok = (); type Error = Error;
  fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Error> { v.serialize(&mut **self) }
  fn end(self) -> Result<(), Error> { Ok(()) }
}

impl<'a> ser::SerializeTupleStruct for &'a mut WireSerializer {
  type Ok = (); type Error = Error;
  fn serialize_field<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Error> { v.serialize(&mut **self) }
  fn end(self) -> Result<(), Error> { Ok(()) }
}

impl<'a> ser::SerializeMap for &'a mut WireSerializer {
  type Ok = (); type Error = Error;
  fn serialize_key<T: Serialize + ?Sized>(&mut self, _: &T) -> Result<(), Error> { Ok(()) }
  fn serialize_value<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Error> { v.serialize(&mut **self) }
  fn end(self) -> Result<(), Error> { Ok(()) }
}

impl<'a> ser::SerializeStruct for &'a mut WireSerializer {
  type Ok = (); type Error = Error;
  fn serialize_field<T: Serialize + ?Sized>(&mut self, _: &'static str, v: &T) -> Result<(), Error> { v.serialize(&mut **self) }
  fn end(self) -> Result<(), Error> { Ok(()) }
}
