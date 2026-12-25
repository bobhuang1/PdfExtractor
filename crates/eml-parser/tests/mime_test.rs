//! Shapes real mail takes that the reader's own unit tests do not state: an
//! encoded word whose payload opens with `=`, boundaries that share a prefix,
//! base64 written without its padding, and bodies that follow one another.

use pdfextractor_eml_parser::read;
use pdfextractor_limits::Limits;
use pdfextractor_text_parser::{Block, TextDocument};

fn texts(doc: &TextDocument) -> Vec<String> {
    doc.items
        .iter()
        .filter_map(|item| match item {
            Block::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn message(source: &str) -> TextDocument {
    let source = source.replace('\n', "\r\n");
    read(source.as_bytes(), &Limits::default()).expect("a message")
}

/// A `Q` word whose first byte is escaped reads `?Q?=E2…`, and the `?=` in it is
/// not the word's end. Every subject that opens with an accent, an emoji or a
/// non-Latin letter is written this way.
#[test]
fn a_q_word_that_opens_with_an_escaped_byte_is_decoded() {
    let doc = message("Subject: =?UTF-8?Q?=C3=89t=C3=A9_2026?=\n\nBody.\n");
    assert_eq!(texts(&doc), ["Été 2026", "Body."]);
    // Two adjacent words are one run, and plain words around them survive.
    let doc = message("Subject: Re: =?UTF-8?Q?=C3=A9a?= =?UTF-8?Q?=C3=A9b?= end\n\nBody.\n");
    assert_eq!(texts(&doc)[0], "Re: éaéb end");
}

/// `=+1` is not an escape: only two hexadecimal digits are.
#[test]
fn a_malformed_escape_is_left_as_written() {
    let doc = message(
        "Subject: s\nContent-Type: text/plain\nContent-Transfer-Encoding: quoted-printable\n\n\
         a=+1b and =41\n",
    );
    assert_eq!(texts(&doc)[1], "a=+1b and A");
}

/// The outer boundary is a prefix of the inner one, as generators that number
/// their boundaries write them: `----part_1` must not split at `----part_12`.
#[test]
fn a_boundary_is_a_whole_line_not_a_prefix() {
    let doc = message(
        "Subject: s\nContent-Type: multipart/mixed; boundary=\"part_1\"\n\n\
         --part_1\nContent-Type: multipart/alternative; boundary=\"part_12\"\n\n\
         --part_12\nContent-Type: text/plain\n\nplain words\n\
         --part_12\nContent-Type: text/html\n\n<p>rich words</p>\n\
         --part_12--\n\
         --part_1--\n",
    );
    assert_eq!(texts(&doc), ["s", "rich words"]);
}

/// Trailing blanks after a boundary are transport padding and still a boundary.
#[test]
fn a_boundary_line_may_carry_trailing_blanks() {
    let doc = message(
        "Subject: s\nContent-Type: multipart/mixed; boundary=b\n\n--b  \n\
         Content-Type: text/plain\n\nwords\n--b-- \n",
    );
    assert_eq!(texts(&doc), ["s", "words"]);
}

/// In `multipart/mixed` the first body is the body; an HTML part after it — a
/// list's footer, a disclaimer — must not replace the message.
#[test]
fn a_mixed_message_keeps_its_first_body() {
    let doc = message(
        "Subject: s\nContent-Type: multipart/mixed; boundary=b\n\n\
         --b\nContent-Type: text/plain\n\nthe message itself\n\
         --b\nContent-Type: text/html\n\n<p>a footer</p>\n--b--\n",
    );
    assert_eq!(texts(&doc), ["s", "the message itself"]);
}

/// The richest alternative is still taken when it is nested in a `related`
/// part beside its pictures, which is how HTML mail with inline pictures is
/// written.
#[test]
fn an_alternative_nested_in_related_is_still_the_richest() {
    let doc = message(
        "Subject: s\nContent-Type: multipart/alternative; boundary=a\n\n\
         --a\nContent-Type: text/plain\n\nplain\n\
         --a\nContent-Type: multipart/related; boundary=r\n\n\
         --r\nContent-Type: text/html\n\n<p>rich</p>\n--r--\n--a--\n",
    );
    assert_eq!(texts(&doc), ["s", "rich"]);
}

/// Base64 with its padding left off, or with stray characters a decoder must
/// ignore (RFC 2045 §6.8), is still the bytes it names.
#[test]
fn base64_without_padding_or_with_stray_characters_is_decoded() {
    for payload in [
        "aGVsbG8gdGhlcmU",
        "aGVs\nbG8g!dGhl\ncmU=",
        "aGVsbG8gdGhlcmU=",
    ] {
        let doc = message(&format!(
            "Subject: s\nContent-Type: text/plain\nContent-Transfer-Encoding: base64\n\n{payload}\n"
        ));
        assert_eq!(texts(&doc)[1], "hello there", "{payload:?}");
    }
}

/// A boundary is searched for by line, so a long one over a body made of the
/// same character costs one pass, not one comparison per byte of each.
#[test]
fn a_long_boundary_over_a_repetitive_body_is_one_pass() {
    let boundary = "-".repeat(200_000);
    let mut source =
        format!("Subject: s\r\nContent-Type: multipart/mixed; boundary=\"{boundary}x\"\r\n\r\n")
            .into_bytes();
    source.extend(std::iter::repeat_n(b'-', 8 << 20));
    let started = std::time::Instant::now();
    let _ = read(&source, &Limits::default());
    assert!(
        started.elapsed() < std::time::Duration::from_secs(10),
        "took {:?}",
        started.elapsed()
    );
}
