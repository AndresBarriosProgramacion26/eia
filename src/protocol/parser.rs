use super::Frame;
use bytes::Bytes;
use thiserror::Error;

pub const MAX_ARRAY_COUNT: usize = 1024;
pub const MAX_BULK_LEN: usize = 16 * 1024 * 1024;
const MAX_DEPTH: usize = 16;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseError {
    #[error("invalid RESP frame")]
    InvalidFrame,
    #[error("invalid RESP length")]
    InvalidLength,
    #[error("RESP frame exceeds size limit")]
    TooLarge,
    #[error("RESP nesting limit exceeded")]
    TooDeep,
}

pub fn parse_frame(input: &[u8]) -> Result<Option<(Frame, usize)>, ParseError> {
    parse_at(input, 0, 0)
}

fn line(input: &[u8], start: usize, max_len: usize) -> Result<Option<(&[u8], usize)>, ParseError> {
    if start >= input.len() {
        return Ok(None);
    }
    if let Some(pos) = input[start..].windows(2).position(|w| w == b"\r\n") {
        let end = start + pos;
        if pos > max_len {
            return Err(ParseError::TooLarge);
        }
        if input[start..end].iter().any(|b| *b == b'\r' || *b == b'\n') {
            return Err(ParseError::InvalidFrame);
        }
        Ok(Some((&input[start..end], end + 2)))
    } else if input[start..].contains(&b'\n') {
        Err(ParseError::InvalidFrame)
    } else if input.len() - start > max_len {
        Err(ParseError::TooLarge)
    } else {
        Ok(None)
    }
}

fn number(input: &[u8]) -> Result<i128, ParseError> {
    if input.is_empty() {
        return Err(ParseError::InvalidLength);
    }
    let s = std::str::from_utf8(input).map_err(|_| ParseError::InvalidLength)?;
    s.parse::<i128>().map_err(|_| ParseError::InvalidLength)
}

fn parse_at(
    input: &[u8],
    start: usize,
    depth: usize,
) -> Result<Option<(Frame, usize)>, ParseError> {
    if depth > MAX_DEPTH {
        return Err(ParseError::TooDeep);
    }
    if start >= input.len() {
        return Ok(None);
    }
    let prefix = input[start];
    match prefix {
        b'+' | b'-' | b':' => {
            let Some((body, end)) = line(
                input,
                start + 1,
                if prefix == b':' { 40 } else { MAX_BULK_LEN },
            )?
            else {
                return Ok(None);
            };
            let frame = match prefix {
                b'+' => Frame::Simple(Bytes::copy_from_slice(body)),
                b'-' => Frame::Error(String::from_utf8_lossy(body).into_owned()),
                _ => Frame::Integer(number(body)?),
            };
            Ok(Some((frame, end)))
        }
        b'$' => {
            let Some((body, data_start)) = line(input, start + 1, 40)? else {
                return Ok(None);
            };
            let len = number(body)?;
            if len == -1 {
                return Ok(Some((Frame::Bulk(None), data_start)));
            }
            if len < 0 {
                return Err(ParseError::InvalidLength);
            }
            if len > MAX_BULK_LEN as i128 {
                return Err(ParseError::TooLarge);
            }
            let len = len as usize;
            let end = data_start
                .checked_add(len)
                .and_then(|n| n.checked_add(2))
                .ok_or(ParseError::TooLarge)?;
            if end > input.len() {
                return Ok(None);
            }
            if &input[end - 2..end] != b"\r\n" {
                return Err(ParseError::InvalidFrame);
            }
            Ok(Some((
                Frame::Bulk(Some(Bytes::copy_from_slice(&input[data_start..end - 2]))),
                end,
            )))
        }
        b'*' => {
            let Some((body, mut cursor)) = line(input, start + 1, 40)? else {
                return Ok(None);
            };
            let count = number(body)?;
            if count == -1 {
                return Ok(Some((Frame::NullArray, cursor)));
            }
            if count < 0 {
                return Err(ParseError::InvalidLength);
            }
            if count > MAX_ARRAY_COUNT as i128 {
                return Err(ParseError::TooLarge);
            }
            let mut frames = Vec::with_capacity(count as usize);
            for _ in 0..count {
                let Some((frame, end)) = parse_at(input, cursor, depth + 1)? else {
                    return Ok(None);
                };
                frames.push(frame);
                cursor = end;
            }
            Ok(Some((Frame::Array(frames), cursor)))
        }
        _ => Err(ParseError::InvalidFrame),
    }
}
