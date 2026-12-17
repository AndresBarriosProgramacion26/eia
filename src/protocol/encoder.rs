use bytes::Bytes;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Frame {
    Simple(Bytes),
    Error(String),
    Integer(i128),
    Bulk(Option<Bytes>),
    Array(Vec<Frame>),
    NullArray,
}

impl Frame {
    pub fn simple(s: &str) -> Self {
        Self::Simple(Bytes::copy_from_slice(s.as_bytes()))
    }
    pub fn bulk(s: impl Into<Bytes>) -> Self {
        Self::Bulk(Some(s.into()))
    }
    pub fn err(s: impl Into<String>) -> Self {
        Self::Error(s.into())
    }
}

pub fn encode(frame: &Frame) -> Vec<u8> {
    let mut out = Vec::new();
    encode_into(frame, &mut out);
    out
}

fn encode_into(frame: &Frame, out: &mut Vec<u8>) {
    match frame {
        Frame::Simple(value) => {
            out.push(b'+');
            out.extend_from_slice(value);
            out.extend_from_slice(b"\r\n");
        }
        Frame::Error(value) => {
            out.push(b'-');
            out.extend(
                value
                    .bytes()
                    .map(|b| if b == b'\r' || b == b'\n' { b' ' } else { b }),
            );
            out.extend_from_slice(b"\r\n");
        }
        Frame::Integer(value) => {
            out.push(b':');
            out.extend_from_slice(value.to_string().as_bytes());
            out.extend_from_slice(b"\r\n");
        }
        Frame::Bulk(None) => out.extend_from_slice(b"$-1\r\n"),
        Frame::Bulk(Some(value)) => {
            out.push(b'$');
            out.extend_from_slice(value.len().to_string().as_bytes());
            out.extend_from_slice(b"\r\n");
            out.extend_from_slice(value);
            out.extend_from_slice(b"\r\n");
        }
        Frame::Array(values) => {
            out.push(b'*');
            out.extend_from_slice(values.len().to_string().as_bytes());
            out.extend_from_slice(b"\r\n");
            for value in values {
                encode_into(value, out);
            }
        }
        Frame::NullArray => out.extend_from_slice(b"*-1\r\n"),
    }
}
