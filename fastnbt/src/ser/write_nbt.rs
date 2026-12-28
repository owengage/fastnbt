use std::convert::TryInto;
use std::io::Write;

use byteorder::{BigEndian, WriteBytesExt};

use crate::error::{Error, Result};
use crate::Tag;

pub(crate) trait WriteNbt: Write {
    fn write_tag(&mut self, tag: Tag) -> Result<()> {
        self.write_u8(tag as u8)?;
        Ok(())
    }

    fn write_size_prefixed_str(&mut self, key: &str) -> Result<()> {
        self.write_size_prefixed_bytes(&cesu8::to_java_cesu8(key))
    }

    /// Write an already encoded (Java CESU-8) string with its length prefix.
    ///
    /// Errors if the length does not fit the u16 prefix. Truncating the length
    /// would cause the rest of the string to be read back as NBT structure.
    fn write_size_prefixed_bytes(&mut self, bytes: &[u8]) -> Result<()> {
        let len: u16 = bytes
            .len()
            .try_into()
            .map_err(|_| Error::string_too_long(bytes.len()))?;
        self.write_u16::<BigEndian>(len)?;
        self.write_all(bytes)?;
        Ok(())
    }

    fn write_len(&mut self, len: usize) -> Result<()> {
        self.write_i32::<BigEndian>(
            len.try_into()
                .map_err(|_| Error::bespoke("len too large".to_owned()))?,
        )?;

        Ok(())
    }
}

impl<T> WriteNbt for T where T: Write {}
