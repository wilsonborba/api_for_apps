//! Shared bulk import payload parsing for JSON arrays, raw CSV, and multipart uploads.
use crate::domain::services::auth;
use axum::{body::Bytes, http::HeaderMap};
use serde_json::Value;

pub const MAX_IMPORT_BYTES: usize = 5 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportFormat {
    Json,
    Csv,
}

/// Parses optional `?dry_run=true|false` query parameter. Rejects unknown query keys.
pub fn parse_dry_run(query: Option<&str>) -> Result<bool, &'static str> {
    let Some(q) = query.filter(|q| !q.is_empty()) else {
        return Ok(false);
    };
    let mut dry_run = None;
    for (k, v) in url::form_urlencoded::parse(q.as_bytes()) {
        if k != "dry_run" || dry_run.is_some() {
            return Err("Only the dry_run query parameter is accepted.");
        }
        dry_run = Some(match v.trim().to_ascii_lowercase().as_str() {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => return Err("dry_run must be true or false."),
        });
    }
    Ok(dry_run.unwrap_or(false))
}

fn sniff_format(
    content_type: &str,
    filename: Option<&str>,
    data: &[u8],
) -> Result<ImportFormat, &'static str> {
    let media = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if media == "application/json" || media.ends_with("+json") {
        return Ok(ImportFormat::Json);
    }
    if matches!(
        media.as_str(),
        "text/csv" | "application/csv" | "text/plain"
    ) {
        return Ok(ImportFormat::Csv);
    }
    if let Some(name) = filename {
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".json") {
            return Ok(ImportFormat::Json);
        }
        if lower.ends_with(".csv") {
            return Ok(ImportFormat::Csv);
        }
    }
    if media.is_empty() || media == "application/octet-stream" {
        let trimmed = data.iter().copied().find(|b| !b.is_ascii_whitespace());
        return match trimmed {
            Some(b'[') | Some(b'{') => Ok(ImportFormat::Json),
            Some(_) => Ok(ImportFormat::Csv),
            None => Err("Import payload is empty."),
        };
    }
    Err("Unsupported import Content-Type. Use application/json, text/csv, or multipart/form-data.")
}

/// Extracts raw import bytes and detected format from JSON, CSV, or multipart/form-data body.
pub async fn extract_payload(
    headers: &HeaderMap,
    body: Bytes,
) -> Result<(ImportFormat, Vec<u8>), &'static str> {
    if body.len() > MAX_IMPORT_BYTES {
        return Err("Import payload exceeds maximum allowed size of 5 MB.");
    }
    let content_type = auth::header(headers, "content-type");
    let media = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();

    if media == "multipart/form-data" {
        let boundary = multer::parse_boundary(content_type)
            .map_err(|_| "Invalid multipart/form-data boundary.")?;
        let stream =
            futures_util::stream::once(async move { Ok::<_, std::convert::Infallible>(body) });
        let mut multipart = multer::Multipart::new(stream, boundary);
        let mut fallback: Option<(String, Option<String>, Vec<u8>)> = None;
        while let Ok(Some(field)) = multipart.next_field().await {
            let is_named_file = field.name() == Some("file");
            let filename = field.file_name().map(str::to_owned);
            let field_ct = field
                .content_type()
                .map(ToString::to_string)
                .unwrap_or_default();
            let bytes = field
                .bytes()
                .await
                .map_err(|_| "Failed to read multipart upload field.")?;
            if bytes.len() > MAX_IMPORT_BYTES {
                return Err("Import payload exceeds maximum allowed size of 5 MB.");
            }
            if is_named_file {
                let format = sniff_format(&field_ct, filename.as_deref(), &bytes)?;
                return Ok((format, bytes.to_vec()));
            }
            if fallback.is_none() && (filename.is_some() || !bytes.is_empty()) {
                fallback = Some((field_ct, filename, bytes.to_vec()));
            }
        }
        let Some((field_ct, filename, bytes)) = fallback else {
            return Err("Multipart upload must include a file field.");
        };
        let format = sniff_format(&field_ct, filename.as_deref(), &bytes)?;
        return Ok((format, bytes));
    }

    let format = sniff_format(content_type, None, &body)?;
    Ok((format, body.to_vec()))
}

/// Parses a JSON array or `{"rows": [...]}` object into per-row JSON values.
pub fn parse_json_rows(bytes: &[u8]) -> Result<Vec<Value>, &'static str> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid JSON import payload.")?;
    match value {
        Value::Array(items) => Ok(items),
        Value::Object(mut map) => {
            if map.len() == 1
                && let Some(Value::Array(items)) = map.remove("rows")
            {
                return Ok(items);
            }
            Err("JSON import payload must be an array of row objects.")
        }
        _ => Err("JSON import payload must be an array of row objects."),
    }
}

/// Parses RFC 4180 UTF-8 CSV into normalized lowercase headers and raw data rows.
pub fn parse_csv(bytes: &[u8]) -> Result<(Vec<String>, Vec<Vec<String>>), &'static str> {
    let text = std::str::from_utf8(bytes).map_err(|_| "CSV payload must be valid UTF-8.")?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
            continue;
        }
        match ch {
            '"' => {
                if field.trim().is_empty() {
                    field.clear();
                    in_quotes = true;
                } else {
                    return Err("Malformed CSV quote inside unquoted field.");
                }
            }
            ',' => {
                row.push(std::mem::take(&mut field));
            }
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                row.push(std::mem::take(&mut field));
                records.push(std::mem::take(&mut row));
            }
            '\n' => {
                row.push(std::mem::take(&mut field));
                records.push(std::mem::take(&mut row));
            }
            other => field.push(other),
        }
    }
    if in_quotes {
        return Err("Malformed CSV: unclosed quoted field.");
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        records.push(row);
    }

    let mut non_empty = records
        .into_iter()
        .filter(|r| !(r.len() == 1 && r[0].trim().is_empty()));
    let Some(raw_headers) = non_empty.next() else {
        return Err("CSV payload is missing a header row.");
    };
    let headers: Vec<String> = raw_headers
        .into_iter()
        .map(|h| h.trim().to_ascii_lowercase())
        .collect();
    if headers.is_empty() || headers.iter().any(|h| h.is_empty()) {
        return Err("CSV header row contains an empty column name.");
    }
    let mut seen = std::collections::HashSet::new();
    for h in &headers {
        if !seen.insert(h.as_str()) {
            return Err("CSV header row contains duplicate column names.");
        }
    }
    let rows: Vec<Vec<String>> = non_empty.collect();
    Ok((headers, rows))
}
