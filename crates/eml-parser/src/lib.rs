//! Reading an e-mail message into the flow document model.
//!
//! A message is a block of headers and a body (RFC 5322), and the body is
//! usually MIME: a tree of parts, each stating its own media type, transfer
//! encoding and disposition. The subject is the document's title; the body is
//! read once, from the richest alternative the message offers; and every
//! picture part — an attachment or an inline picture — is carried as the
//! `data:` URI the flow readers already understand, so the pipeline writes it
//! beside the JSON the way every other format's pictures are written.
//!
//! What is not read: the address, date and threading headers (nothing in the
//! document model holds them), a non-picture attachment (there is nowhere to
//! put its bytes), a body that is neither `text/plain` nor `text/html`, an
//! inline picture's `cid:` reference left as written inside its HTML, and a
//! transfer encoding other than base64, quoted-printable and the identity
//! encodings. A charset is decoded the way the flow readers decode one: UTF-8
//! and UTF-16 by their bytes, anything else as CP1252, which is close enough
//! to the Latin-1 most mail states.

use anyhow::{bail, Context, Result};
use pdfextractor_limits::Limits;
use pdfextractor_text_parser::{flow_units, Block, TextDocument};
use std::collections::HashMap;

/// The media type an e-mail message is published under.
pub const MIMETYPE: &str = "message/rfc822";

/// Deepest multipart nesting this reads: a message is not a document tree.
const MAX_DEPTH: usize = 16;

/// Most parts one message may hold, attachments counted.
const MAX_PARTS: usize = 256;

/// Read an e-mail message as the blocks a flow document is made of.
///
/// The subject becomes the document's `title`, ahead of the body. A message
/// with neither a text nor an HTML body is refused rather than returned empty:
/// it carries nothing the model can hold.
pub fn read(data: &[u8], limits: &Limits) -> Result<TextDocument> {
    limits.check_input(data.len())?;
    let (header_bytes, _) = split_message(data);
    let headers = Headers::parse(header_bytes);
    if headers.fields.is_empty() {
        bail!("the message states no headers, so it is not an e-mail");
    }

    let mut message = Message::default();
    let mut parts = 0usize;
    walk(data, 0, &mut parts, &mut message)?;

    let mut items: Vec<Block> = Vec::new();
    if let Some(subject) = headers.get("subject") {
        let subject = decode_words(subject).trim().to_string();
        if !subject.is_empty() {
            items.push(Block::labelled(subject, "title", None, None));
        }
    }
    let Some(Body { rank, text: body }) = message.body else {
        bail!("the message has no text or HTML body");
    };
    let parsed = if rank == 2 {
        pdfextractor_text_parser::html::parse_with_limits(body.as_bytes(), limits)
            .context("reading the message's HTML body")?
    } else {
        pdfextractor_text_parser::text::parse_plain_with_limits(body.as_bytes(), limits)
            .context("reading the message's text body")?
    };
    items.extend(parsed.items);
    for picture in message.pictures {
        items.push(Block::Picture {
            alt: picture.alt,
            source: data_uri(picture.mime, &picture.data),
        });
    }
    // The subject and the pictures are blocks of the same document the body
    // reader priced on its own, so the whole is what the flow budget charges.
    limits.check_flow_blocks(flow_units(&items))?;

    Ok(TextDocument {
        items,
        ..Default::default()
    })
}

/// The headers of one part, unfolded, with each name lowercased.
struct Headers {
    fields: Vec<(String, String)>,
}

impl Headers {
    /// Read a header block: one `name: value` per line, continuations folded
    /// into the line they belong to.
    fn parse(block: &[u8]) -> Self {
        let text = pdfextractor_text_parser::decode(block);
        let mut fields: Vec<(String, String)> = Vec::new();
        for line in text.lines() {
            if line.starts_with(' ') || line.starts_with('\t') {
                // A folded continuation is the same value; the line break that
                // folded it is whitespace the reader sees, so it is a space.
                if let Some((_, value)) = fields.last_mut() {
                    value.push(' ');
                    value.push_str(line.trim());
                }
                continue;
            }
            if let Some((name, value)) = line.split_once(':') {
                fields.push((name.trim().to_ascii_lowercase(), value.trim().to_string()));
            }
        }
        Self { fields }
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(field, _)| field == name)
            .map(|(_, value)| value.as_str())
    }
}

/// A part's `Content-Type`: the media type and the parameters it states.
struct ContentType {
    mime: String,
    parameters: HashMap<String, String>,
}

impl ContentType {
    fn of(headers: &Headers) -> Self {
        let Some(value) = headers.get("content-type") else {
            // RFC 2045's default: a body with no declaration is plain US-ASCII.
            return Self {
                mime: "text/plain".to_string(),
                parameters: HashMap::new(),
            };
        };
        let (mime, parameters) = split_parameters(value);
        let mime = mime.trim().to_ascii_lowercase();
        Self {
            mime: if mime.is_empty() {
                "text/plain".to_string()
            } else {
                mime
            },
            parameters,
        }
    }

    fn is(&self, wanted: &str) -> bool {
        self.mime == wanted
    }

    fn parameter(&self, name: &str) -> Option<&str> {
        self.parameters.get(name).map(String::as_str)
    }
}

/// What one walk of the MIME tree found: the body to read and the pictures to
/// carry.
#[derive(Default)]
struct Message {
    /// The body found so far; the document is read from this one and no other.
    body: Option<Body>,
    pictures: Vec<Picture>,
}

/// One body candidate.
struct Body {
    /// How much it can say: 1 plain text, 2 HTML.
    rank: u8,
    text: String,
}

/// One picture the message carries.
struct Picture {
    alt: String,
    mime: &'static str,
    data: Vec<u8>,
}

/// Walk one part of the message, collecting its body and its pictures.
fn walk(part: &[u8], depth: usize, parts: &mut usize, message: &mut Message) -> Result<()> {
    *parts += 1;
    if *parts > MAX_PARTS {
        bail!("the message holds more than {MAX_PARTS} MIME parts");
    }
    if depth > MAX_DEPTH {
        bail!("the message nests MIME parts more than {MAX_DEPTH} deep");
    }
    let (header_bytes, body) = split_message(part);
    let headers = Headers::parse(header_bytes);
    let content = ContentType::of(&headers);

    if content.mime.starts_with("multipart/") {
        let Some(boundary) = content.parameter("boundary") else {
            bail!("the message's {} part states no boundary", content.mime);
        };
        let alternative = content.is("multipart/alternative");
        // The container's own body, chosen by its own rule before the parent's
        // is applied to it: exactly one alternative is the body, the richest
        // the message offers, while in `mixed` and its kin the first body is the
        // body and what follows it (a list's footer, a disclaimer) is not. A
        // picture is carried from any part of either.
        let mut chosen: Option<Body> = None;
        for child in split_on_boundary(body, boundary) {
            let outer = message.body.take();
            walk(child, depth + 1, parts, message)?;
            let found = std::mem::replace(&mut message.body, outer);
            let better = match (&chosen, &found) {
                (None, _) => true,
                (Some(best), Some(found)) => alternative && found.rank > best.rank,
                (Some(_), None) => false,
            };
            if better {
                chosen = found;
            }
        }
        if message.body.is_none() {
            message.body = chosen;
        }
        return Ok(());
    }

    let disposition = headers.get("content-disposition").map(split_parameters);
    let is_attachment = disposition
        .as_ref()
        .is_some_and(|(kind, _)| kind.trim().eq_ignore_ascii_case("attachment"));
    let filename = disposition
        .as_ref()
        .and_then(|(_, parameters)| parameters.get("filename"))
        .cloned()
        .or_else(|| content.parameter("name").map(str::to_string));
    let data = transfer_decoded(headers.get("content-transfer-encoding"), body);

    if content.mime.starts_with("image/") {
        // A picture is a picture whether the message calls it an attachment or
        // draws it inside the body: it is written out either way. A media type
        // the shared table does not carry cannot be written to a file, so it is
        // left unread rather than guessed at.
        if let Some(format) = pdfextractor_picture_formats::format_for_mime(&content.mime) {
            message.pictures.push(Picture {
                alt: filename.map(|name| decode_words(&name)).unwrap_or_default(),
                mime: format.mime,
                data,
            });
        }
        return Ok(());
    }
    if is_attachment {
        // A non-picture attachment's bytes have nowhere in the document model
        // to go; the body is what a document holds.
        return Ok(());
    }

    let rank = match content.mime.as_str() {
        "text/html" => 2u8,
        "text/plain" => 1,
        _ => return Ok(()),
    };
    message.body = Some(Body {
        rank,
        text: pdfextractor_text_parser::decode(&data),
    });
    Ok(())
}

/// Split a part into its header block and its body, at the first blank line.
fn split_message(data: &[u8]) -> (&[u8], &[u8]) {
    let mut at = 0;
    while at < data.len() {
        let end = data[at..]
            .iter()
            .position(|&byte| byte == b'\n')
            .map_or(data.len(), |offset| at + offset + 1);
        let line = &data[at..end];
        let line = line.strip_suffix(b"\n").unwrap_or(line);
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() {
            return (&data[..at], &data[end..]);
        }
        at = end;
    }
    (data, &[])
}

/// The parts a multipart body holds, split at its boundary lines.
///
/// A delimiter is a whole line: `--boundary`, then `--` when it closes, then
/// nothing but blanks (RFC 2046 §5.1.1). The line has to be read whole, because
/// generators number their boundaries and `part_1` begins `part_12`; and it is
/// looked for line by line, so a long boundary over a repetitive body costs one
/// pass. The line break before a delimiter belongs to the delimiter, not to the
/// part, so it is trimmed.
fn split_on_boundary<'a>(body: &'a [u8], boundary: &str) -> Vec<&'a [u8]> {
    let mut parts = Vec::new();
    let mut open: Option<usize> = None;
    let mut at = 0;
    while at < body.len() {
        let next = body[at..]
            .iter()
            .position(|&byte| byte == b'\n')
            .map_or(body.len(), |offset| at + offset + 1);
        if let Some(closing) = delimiter(&body[at..next], boundary.as_bytes()) {
            if let Some(start) = open.take() {
                parts.push(without_line_break(&body[start..at.max(start)]));
            }
            if closing {
                return parts;
            }
            open = Some(next);
        }
        at = next;
    }
    // A message cut short still holds the part it was in the middle of.
    if let Some(start) = open {
        parts.push(&body[start..]);
    }
    parts
}

/// Whether `line` is a delimiter of `boundary`, and whether it is the closing one.
fn delimiter(line: &[u8], boundary: &[u8]) -> Option<bool> {
    let rest = line.strip_prefix(b"--")?.strip_prefix(boundary)?;
    let blank = |rest: &[u8]| rest.iter().all(u8::is_ascii_whitespace);
    if blank(rest) {
        return Some(false);
    }
    rest.strip_prefix(b"--").is_some_and(blank).then_some(true)
}

/// `part` without the one line break that ends it.
fn without_line_break(part: &[u8]) -> &[u8] {
    let part = part.strip_suffix(b"\n").unwrap_or(part);
    part.strip_suffix(b"\r").unwrap_or(part)
}

/// A header value's media type or disposition, and its `;`-separated
/// parameters.
///
/// A quoted parameter may hold `;` — a boundary can — so the split respects
/// quotes, and the quotes around a value are removed once it is whole.
fn split_parameters(value: &str) -> (String, HashMap<String, String>) {
    let mut segments: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut escaped = false;
    for character in value.chars() {
        if escaped {
            current.push(character);
            escaped = false;
            continue;
        }
        match character {
            '\\' if quoted => {
                current.push(character);
                escaped = true;
            }
            '"' => {
                quoted = !quoted;
                current.push(character);
            }
            ';' if !quoted => {
                segments.push(std::mem::take(&mut current));
            }
            _ => current.push(character),
        }
    }
    segments.push(current);

    let head = segments.remove(0).trim().to_string();
    let mut parameters = HashMap::new();
    for segment in segments {
        let Some((key, value)) = segment.split_once('=') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let mut value = value.trim().to_string();
        if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
            value = value[1..value.len() - 1].to_string();
        }
        let value = value.replace("\\\"", "\"").replace("\\\\", "\\");
        if !key.is_empty() {
            parameters.insert(key, value);
        }
    }
    (head, parameters)
}

/// A body's bytes, with its transfer encoding undone.
fn transfer_decoded(encoding: Option<&str>, body: &[u8]) -> Vec<u8> {
    match encoding
        .map(|value| value.trim().to_ascii_lowercase())
        .as_deref()
    {
        Some("base64") => base64_decoded(body).unwrap_or_else(|| body.to_vec()),
        Some("quoted-printable") => quoted_printable(body),
        // `7bit`, `8bit`, `binary`: the bytes as written.
        _ => body.to_vec(),
    }
}

/// Base64 as mail writes it: characters outside the alphabet are ignored (RFC
/// 2045 §6.8), the first `=` ends the payload, and padding a writer left off is
/// not missed.
fn base64_decoded(body: &[u8]) -> Option<Vec<u8>> {
    use base64::alphabet::STANDARD;
    use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
    const LENIENT: GeneralPurpose = GeneralPurpose::new(
        &STANDARD,
        GeneralPurposeConfig::new()
            .with_decode_padding_mode(DecodePaddingMode::Indifferent)
            .with_decode_allow_trailing_bits(true),
    );
    let payload: Vec<u8> = body
        .iter()
        .copied()
        .take_while(|&byte| byte != b'=')
        .filter(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/'))
        .collect();
    base64::Engine::decode(&LENIENT, &payload).ok()
}

/// The byte two hexadecimal digits name, and nothing looser: `from_str_radix`
/// alone would take `+1` for a number.
fn hex_byte(pair: &[u8]) -> Option<u8> {
    let digit = |byte: u8| (byte as char).to_digit(16);
    match pair {
        [high, low] => Some((digit(*high)? * 16 + digit(*low)?) as u8),
        _ => None,
    }
}

/// Quoted-printable: `=XX` is a byte, `=` ending a line is a soft break.
fn quoted_printable(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len());
    let mut at = 0;
    while at < body.len() {
        if body[at] == b'=' {
            if body.get(at + 1) == Some(&b'\n') {
                at += 2;
                continue;
            }
            if body.get(at + 1) == Some(&b'\r') && body.get(at + 2) == Some(&b'\n') {
                at += 3;
                continue;
            }
            match body.get(at + 1..at + 3).and_then(hex_byte) {
                Some(byte) => {
                    out.push(byte);
                    at += 3;
                }
                None => {
                    out.push(b'=');
                    at += 1;
                }
            }
        } else {
            out.push(body[at]);
            at += 1;
        }
    }
    out
}

/// A header value with its RFC 2047 encoded words decoded.
///
/// Adjacent encoded words are one run: the whitespace between two of them is
/// the folding between the words of one value, not a space the writer meant.
fn decode_words(value: &str) -> String {
    let mut out = String::new();
    let mut rest = value;
    let mut last_was_word = false;
    while let Some(start) = rest.find("=?") {
        let before = &rest[..start];
        if !(last_was_word && before.trim().is_empty()) {
            out.push_str(before);
        }
        // The word ends at the `?=` after its payload, which starts past the
        // third `?`: a `Q` payload that opens with an escape writes `?Q?=E2`,
        // whose `?=` ends nothing.
        let payload = rest[start + 2..]
            .match_indices('?')
            .nth(1)
            .map(|(offset, _)| start + 2 + offset + 1);
        let Some(end) =
            payload.and_then(|from| rest[from..].find("?=").map(|offset| from + offset - start))
        else {
            out.push_str(&rest[start..]);
            return out;
        };
        let word = &rest[start..start + end + 2];
        match encoded_word(word) {
            Some(decoded) => {
                out.push_str(&decoded);
                last_was_word = true;
            }
            None => {
                out.push_str(word);
                last_was_word = false;
            }
        }
        rest = &rest[start + end + 2..];
    }
    out.push_str(rest);
    out
}

/// One `=?charset?B?payload?=` or `=?charset?Q?payload?=` word.
fn encoded_word(word: &str) -> Option<String> {
    let inner = word.strip_prefix("=?")?.strip_suffix("?=")?;
    let mut fields = inner.splitn(3, '?');
    let _charset = fields.next()?;
    let encoding = fields.next()?;
    let payload = fields.next()?;
    let bytes = match encoding.to_ascii_uppercase().as_str() {
        "B" => base64_decoded(payload.as_bytes())?,
        // In a Q word `_` stands for a space and `=XX` for a byte.
        "Q" => {
            let mut out = Vec::with_capacity(payload.len());
            let bytes = payload.as_bytes();
            let mut at = 0;
            while at < bytes.len() {
                match bytes[at] {
                    b'_' => out.push(b' '),
                    b'=' if at + 2 < bytes.len() => {
                        out.push(hex_byte(&bytes[at + 1..at + 3])?);
                        at += 3;
                        continue;
                    }
                    byte => out.push(byte),
                }
                at += 1;
            }
            out
        }
        _ => return None,
    };
    Some(pdfextractor_text_parser::decode(&bytes))
}

/// A picture's bytes as the `data:` URI a flow document carries.
fn data_uri(mime: &str, data: &[u8]) -> String {
    format!(
        "data:{mime};base64,{}",
        base64::Engine::encode(&base64::engine::general_purpose::STANDARD, data)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-pixel PNG: the tests never decode it, only carry its bytes.
    const PNG: &[u8] = &[
        0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, b'I', b'H', b'D',
        b'R', 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f,
        0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0a, b'I', b'D', b'A', b'T', 0x78, 0x9c, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0d, 0x0a, 0x2d, b'\xb4', 0x00, 0x00, 0x00, 0x00,
        b'I', b'E', b'N', b'D', b'\xae', b'B', 0x60, b'\x82',
    ];

    fn texts(doc: &TextDocument) -> Vec<(&str, &str)> {
        doc.items
            .iter()
            .filter_map(|item| match item {
                Block::Text { text, label, .. } => Some((label.as_str(), text.as_str())),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_subject_is_the_title_and_an_encoded_word_is_decoded() {
        let encoded = base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            "Quarterly update — Q4",
        );
        let message = format!(
            "Subject: =?UTF-8?B?{encoded}?=\r\nMIME-Version: 1.0\r\n\
             Content-Type: text/plain; charset=utf-8\r\n\r\nHello from the message.\r\n"
        );
        let doc = read(message.as_bytes(), &Limits::default()).expect("a message");
        assert_eq!(
            texts(&doc),
            [
                ("title", "Quarterly update — Q4"),
                ("paragraph", "Hello from the message."),
            ]
        );
    }

    #[test]
    fn a_multipart_alternative_is_read_once_from_its_html_part() {
        let message = "Subject: Hello\r\n\
             Content-Type: multipart/alternative; boundary=\"alt-1\"\r\n\r\n\
             --alt-1\r\nContent-Type: text/plain\r\n\r\nThe plain version.\r\n\
             --alt-1\r\nContent-Type: text/html\r\n\r\n\
             <html><body><p>The HTML version.</p></body></html>\r\n\
             --alt-1--\r\n";
        let doc = read(message.as_bytes(), &Limits::default()).expect("a message");
        assert_eq!(
            texts(&doc),
            [("title", "Hello"), ("paragraph", "The HTML version.")],
            "the bodies were not read once, or the plain version won"
        );
    }

    #[test]
    fn a_picture_attachment_is_carried_as_the_uri_a_flow_document_reads() {
        let payload = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, PNG);
        let message = format!(
            "Subject: A chart\r\n\
             Content-Type: multipart/mixed; boundary=\"mixed-1\"\r\n\r\n\
             --mixed-1\r\nContent-Type: text/plain\r\n\r\nSee the chart.\r\n\
             --mixed-1\r\nContent-Type: image/png; name=\"chart.png\"\r\n\
             Content-Disposition: attachment; filename=\"chart.png\"\r\n\
             Content-Transfer-Encoding: base64\r\n\r\n{payload}\r\n\
             --mixed-1--\r\n"
        );
        let doc = read(message.as_bytes(), &Limits::default()).expect("a message");
        let picture = doc
            .items
            .iter()
            .find_map(|item| match item {
                Block::Picture { alt, source } => Some((alt.as_str(), source.as_str())),
                _ => None,
            })
            .expect("the message's picture");
        assert_eq!(picture.0, "chart.png");
        assert!(
            picture.1.starts_with("data:image/png;base64,"),
            "{}",
            picture.1
        );
        let payload = picture
            .1
            .split_once(";base64,")
            .map(|(_, payload)| payload)
            .expect("a base64 payload");
        let decoded = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, payload)
            .expect("the payload decodes");
        assert_eq!(decoded, PNG, "the attachment's own bytes were not carried");
    }

    #[test]
    fn a_quoted_printable_body_is_decoded() {
        let message = "Subject: QP\r\nContent-Type: text/plain; charset=utf-8\r\n\
             Content-Transfer-Encoding: quoted-printable\r\n\r\n\
             Caf=C3=A9, one =3D two, and a soft =\r\nbreak.\r\n";
        let doc = read(message.as_bytes(), &Limits::default()).expect("a message");
        assert_eq!(
            texts(&doc),
            [
                ("title", "QP"),
                ("paragraph", "Café, one = two, and a soft break.")
            ]
        );
    }

    #[test]
    fn a_folded_header_and_a_folded_parameter_are_read() {
        let message = "Subject: A folded\r\n subject\r\n\
             Content-Type: multipart/mixed;\r\n boundary=\"folded-1\"\r\n\r\n\
             --folded-1\r\nContent-Type: text/plain\r\n\r\nThe body.\r\n\
             --folded-1--\r\n";
        let doc = read(message.as_bytes(), &Limits::default()).expect("a message");
        assert_eq!(
            texts(&doc),
            [("title", "A folded subject"), ("paragraph", "The body.")]
        );
    }

    #[test]
    fn a_message_with_no_body_is_refused() {
        let message =
            "Subject: Nothing\r\nContent-Type: image/png\r\nContent-Transfer-Encoding: base64\r\n\r\nAAAA\r\n";
        let error =
            read(message.as_bytes(), &Limits::default()).expect_err("a message with no body");
        assert!(
            error.to_string().contains("no text or HTML body"),
            "{error}"
        );
    }

    #[test]
    fn a_message_over_the_flow_budget_is_refused() {
        let message = "Subject: Long\r\nContent-Type: text/plain\r\n\r\nOne.\r\n\r\nTwo.\r\n";
        let limits = Limits {
            max_flow_blocks: 2,
            ..Limits::default()
        };
        let error = read(message.as_bytes(), &limits).expect_err("a message over its budget");
        // The title and two paragraphs: three flow units against a budget of two.
        assert!(
            error.to_string().contains("3 blocks"),
            "the subject and the body were not both charged: {error}"
        );
    }
}
