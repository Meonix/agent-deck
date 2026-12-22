//! One image of a tool result, read again from the session's transcript (SRS-FR-222).

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

use serde_json::Value;

use crate::transcript::result_images;

pub const MAX_IMAGE_BYTES: usize = 10_485_760;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageError {
    TooLarge,
    NotFound,
    Unreadable,
}

impl ImageError {
    /// The error string the window receives.
    pub fn code(self) -> &'static str {
        match self {
            ImageError::TooLarge => "too_large",
            ImageError::NotFound => "not_found",
            ImageError::Unreadable => "unreadable",
        }
    }
}

/// Image `index` of the result of `tool_use_id`, counted as `ChatItem::Result.images` counts,
/// as a `data:` URL.
pub fn read_image(
    transcript: &Path,
    tool_use_id: &str,
    index: usize,
) -> Result<String, ImageError> {
    let file = File::open(transcript).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => ImageError::NotFound,
        _ => ImageError::Unreadable,
    })?;
    let mut lines = BufReader::new(file);
    let mut line = Vec::new();
    // A last line without its newline is still being written.
    while lines
        .read_until(b'\n', &mut line)
        .map_err(|_| ImageError::Unreadable)?
        > 0
        && line.ends_with(b"\n")
    {
        // Lines that do not name the call are not parsed: a transcript can be large.
        let record = std::str::from_utf8(&line)
            .ok()
            .filter(|text| text.contains(tool_use_id))
            .and_then(|text| serde_json::from_str::<Value>(text).ok());
        if let Some((media_type, data)) = record
            .as_ref()
            .and_then(|record| result_image(record, tool_use_id, index))
        {
            if decoded_len(data) > MAX_IMAGE_BYTES {
                return Err(ImageError::TooLarge);
            }
            return Ok(format!("data:{media_type};base64,{data}"));
        }
        line.clear();
    }
    Err(ImageError::NotFound)
}

fn result_image<'a>(
    record: &'a Value,
    tool_use_id: &str,
    index: usize,
) -> Option<(&'a str, &'a str)> {
    if record["type"] != "user" || record["isMeta"] == true {
        return None;
    }
    record["message"]["content"]
        .as_array()?
        .iter()
        .filter(|block| block["type"] == "tool_result" && block["tool_use_id"] == tool_use_id)
        .find_map(|block| result_images(&block["content"]).nth(index))
}

fn decoded_len(base64: &str) -> usize {
    let padding = base64
        .bytes()
        .rev()
        .take_while(|&b| b == b'=')
        .count()
        .min(2);
    (base64.len() - padding) * 3 / 4
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use std::fs;
    use tempfile::TempDir;

    const CALL: &str = "toolu_01AbCd";
    const PNG: &str = "iVBORw0KGgo=";

    fn image(media_type: &str, data: &str) -> Value {
        json!({"type": "image", "source": {"type": "base64", "media_type": media_type, "data": data}})
    }

    fn result_line(call: &str, content: Value) -> String {
        let block = json!({"type": "tool_result", "tool_use_id": call, "content": content});
        json!({"type": "user", "uuid": "r", "message": {"role": "user", "content": [block]}})
            .to_string()
            + "\n"
    }

    fn transcript(dir: &TempDir, text: &str) -> std::path::PathBuf {
        let path = dir.path().join("s.jsonl");
        fs::write(&path, text).unwrap();
        path
    }

    fn read(text: &str, call: &str, index: usize) -> Result<String, ImageError> {
        let dir = TempDir::new().unwrap();
        read_image(&transcript(&dir, text), call, index)
    }

    /// Base64 text that decodes to `len` bytes.
    fn base64_of(len: usize) -> String {
        let mut text = "AAAA".repeat(len / 3);
        text.push_str(match len % 3 {
            1 => "AA==",
            2 => "AAA=",
            _ => "",
        });
        text
    }

    #[test]
    fn an_image_of_a_result_is_a_data_url() {
        let line = result_line(
            CALL,
            json!([{"type": "text", "text": "x"}, image("image/png", PNG)]),
        );
        assert_eq!(
            read(&line, CALL, 0),
            Ok(format!("data:image/png;base64,{PNG}"))
        );
    }

    #[test]
    fn the_index_counts_only_images_chat_can_show() {
        let line = result_line(
            CALL,
            json!([
                image("image/svg+xml", "PHN2Zy8+"),
                image("image/jpeg", "/9j/"),
                {"type": "image", "source": {"type": "url", "url": "https://x/a.png"}},
                image("image/webp", "UklG"),
                image("image/gif", "R0lG")
            ]),
        );
        assert_eq!(
            read(&line, CALL, 0),
            Ok("data:image/jpeg;base64,/9j/".into())
        );
        assert_eq!(
            read(&line, CALL, 1),
            Ok("data:image/webp;base64,UklG".into())
        );
        assert_eq!(
            read(&line, CALL, 2),
            Ok("data:image/gif;base64,R0lG".into())
        );
        assert_eq!(read(&line, CALL, 3), Err(ImageError::NotFound));
    }

    #[test]
    fn an_unknown_call_or_a_call_named_only_in_text_is_not_found() {
        let lines = result_line(CALL, json!([image("image/png", PNG)]))
            + &result_line("toolu_text", json!(format!("{CALL} was here")));
        assert_eq!(read(&lines, "toolu_none", 0), Err(ImageError::NotFound));
        assert_eq!(read(&lines, "toolu_text", 0), Err(ImageError::NotFound));
        assert_eq!(
            read(&lines, &CALL[..CALL.len() - 1], 0),
            Err(ImageError::NotFound)
        );
    }

    #[test]
    fn a_missing_transcript_is_not_found() {
        let dir = TempDir::new().unwrap();
        assert_eq!(
            read_image(&dir.path().join("none.jsonl"), CALL, 0),
            Err(ImageError::NotFound)
        );
    }

    #[test]
    fn a_meta_record_and_an_assistant_record_are_not_read() {
        let mut meta: Value =
            serde_json::from_str(result_line(CALL, json!([image("image/png", PNG)])).trim())
                .unwrap();
        meta["isMeta"] = json!(true);
        let mut other = meta.clone();
        other["isMeta"] = json!(false);
        other["type"] = json!("assistant");
        let text = format!("{meta}\n{other}\n");
        assert_eq!(read(&text, CALL, 0), Err(ImageError::NotFound));
    }

    #[test]
    fn a_broken_line_is_skipped_and_a_last_line_still_being_written_is_not_read() {
        let whole = result_line(CALL, json!([image("image/png", PNG)]));
        let late = result_line("toolu_late", json!([image("image/png", PNG)]));
        let text = format!("{}\n{whole}{}", &whole[..whole.len() / 2], late.trim_end());
        assert_eq!(
            read(&text, CALL, 0),
            Ok(format!("data:image/png;base64,{PNG}"))
        );
        assert_eq!(read(&text, "toolu_late", 0), Err(ImageError::NotFound));
    }

    #[test]
    fn an_image_of_exactly_10_mb_is_read_and_one_byte_more_is_too_large() {
        let sizes = [MAX_IMAGE_BYTES, MAX_IMAGE_BYTES + 1, MAX_IMAGE_BYTES + 3];
        let blocks: Vec<Value> = sizes
            .iter()
            .map(|&len| image("image/png", &base64_of(len)))
            .collect();
        let line = result_line(CALL, json!(blocks));
        let first = read(&line, CALL, 0).unwrap();
        assert_eq!(
            first.len(),
            "data:image/png;base64,".len() + base64_of(MAX_IMAGE_BYTES).len()
        );
        assert_eq!(read(&line, CALL, 1), Err(ImageError::TooLarge));
        assert_eq!(read(&line, CALL, 2), Err(ImageError::TooLarge));
    }

    #[test]
    fn padding_is_not_counted_as_image_bytes() {
        for len in [MAX_IMAGE_BYTES - 2, MAX_IMAGE_BYTES - 1] {
            let line = result_line(CALL, json!([image("image/png", &base64_of(len))]));
            assert!(read(&line, CALL, 0).is_ok(), "{len}");
        }
    }

    #[test]
    fn a_transcript_that_cannot_be_read_is_unreadable() {
        let dir = TempDir::new().unwrap();
        assert_eq!(read_image(dir.path(), CALL, 0), Err(ImageError::Unreadable));
    }

    #[test]
    fn errors_have_the_window_codes() {
        assert_eq!(ImageError::TooLarge.code(), "too_large");
        assert_eq!(ImageError::NotFound.code(), "not_found");
    }
}
