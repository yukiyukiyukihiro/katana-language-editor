use std::io::{self, Read, Write};

use super::{
    MAX_REQUEST_BYTES, MAX_RESPONSE_BYTES,
    dto::{Request, Response, Role},
    error::ProtocolError,
};

pub struct ProtocolStdio;

impl ProtocolStdio {
    pub fn read_request(reader: impl Read) -> Result<Request, ProtocolError> {
        read_request(reader)
    }

    pub fn write_response(
        writer: impl Write,
        response: &Response,
        expected_role: Role,
    ) -> Result<(), ProtocolError> {
        write_response(writer, response, expected_role)
    }
}

pub(super) fn read_request(reader: impl Read) -> Result<Request, ProtocolError> {
    let mut bytes = Vec::new();
    reader
        .take((MAX_REQUEST_BYTES + 1) as u64)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err(ProtocolError::Invalid("request exceeds 512 KiB"));
    }
    let first = bytes
        .iter()
        .find(|byte| !matches!(**byte, b' ' | b'\n' | b'\r' | b'\t'));
    if first != Some(&b'{') {
        return Err(ProtocolError::Invalid("request must be a JSON object"));
    }
    let request: Request = serde_json::from_slice(&bytes)?;
    request.validate()?;
    Ok(request)
}

pub(super) fn write_response(
    mut writer: impl Write,
    response: &Response,
    expected_role: Role,
) -> Result<(), ProtocolError> {
    response.validate(expected_role)?;
    let mut buffer = BoundedBuffer { bytes: Vec::new() };
    /* WHY: 直列化中の上限違反ではstdoutに成功JSONの断片さえ出さない。 */
    serde_json::to_writer(&mut buffer, response)?;
    writer.write_all(&buffer.bytes)?;
    writer.flush()?;
    Ok(())
}

struct BoundedBuffer {
    bytes: Vec<u8>,
}

impl Write for BoundedBuffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > MAX_RESPONSE_BYTES.saturating_sub(self.bytes.len()) {
            return Err(io::Error::other("response exceeds 8 MiB"));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
