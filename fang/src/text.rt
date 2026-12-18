//! Text on the wire: targets, percent-encoding, queries and status lines.

/// The target's path and query: `/a?b=c` gives `/a` and `b=c`.
pub(crate) fn split_target(target: &[u8]) -> (&[u8], &[u8]) {
    match target.iter().position(|&byte| byte == b'?') {
        Some(at) => (&target[..at], &target[at + 1..]),
        None => (target, &[]),
    }
}

/// Undoes percent-encoding. With `plus_is_space`, as in a query or a form, `+` is a space too.
/// A `%` that two hex digits don't follow stays as it is.
pub(crate) fn percent_decode(bytes: &[u8], plus_is_space: bool) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        if byte == b'%' && i + 2 < bytes.len() {
            if let (Some(high), Some(low)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push(high * 16 + low);
                i += 3;
                continue;
            }
        }
        out.push(if plus_is_space && byte == b'+' { b' ' } else { byte });
        i += 1;
    }
    out
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Decoded text, or `None` if it isn't UTF-8.
pub(crate) fn decode(bytes: &[u8], plus_is_space: bool) -> Option<String> {
    String::from_utf8(percent_decode(bytes, plus_is_space)).ok()
}

/// The pairs of a query or a form, such as `page=2&sort=new`, decoded. A pair that isn't UTF-8 is
/// left out.
pub(crate) fn parse_pairs(bytes: &[u8]) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for part in bytes.split(|&byte| byte == b'&') {
        if part.is_empty() {
            continue;
        }
        let (name, value) = match part.iter().position(|&byte| byte == b'=') {
            Some(at) => (&part[..at], &part[at + 1..]),
            None => (part, &part[part.len()..]),
        };
        if let (Some(name), Some(value)) = (decode(name, true), decode(value, true)) {
            pairs.push((name, value));
        }
    }
    pairs
}

/// The first value of a name among pairs.
pub(crate) fn find<'a>(pairs: &'a [(String, String)], name: &str) -> Option<&'a str> {
    for (key, value) in pairs {
        if key == name {
            return Some(value.as_str());
        }
    }
    None
}

/// Text from bytes that may not be UTF-8, such as a header's value.
pub(crate) fn lossy(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The reason phrase for a status, as in `404 Not Found`.
pub(crate) fn reason(status: u16) -> &'static str {
    match status {
        100 => "Continue",
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        303 => "See Other",
        304 => "Not Modified",
        307 => "Temporary Redirect",
        308 => "Permanent Redirect",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        413 => "Content Too Large",
        415 => "Unsupported Media Type",
        422 => "Unprocessable Content",
        429 => "Too Many Requests",
        431 => "Request Header Fields Too Large",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "",
    }
}
