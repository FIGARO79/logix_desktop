//! The Rust port of `src/utils/gs1Batch/batchParser.js`.

#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::borrow::Cow;
use std::collections::HashSet;

fn is_js_ws(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'..='\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_ws)
}

fn parse_pos_int(s: &str) -> i64 {
    let mut bytes = js_trim(s).as_bytes().iter().copied().peekable();
    let neg = match bytes.peek().copied() {
        Some(b'-') => {
            bytes.next();
            true
        }
        Some(b'+') => {
            bytes.next();
            false
        }
        _ => false,
    };
    let mut acc: i64 = 0;
    let mut has_digit = false;
    for b in bytes {
        if b.is_ascii_digit() {
            has_digit = true;
            acc = acc.saturating_mul(10).saturating_add(i64::from(b - b'0'));
        } else {
            break;
        }
    }
    if !has_digit || neg || acc <= 0 {
        0
    } else {
        acc
    }
}

fn strip_aim(s: &str) -> &str {
    let b = s.as_bytes();
    if b.first() != Some(&b']') {
        return s;
    }
    let n = b[1..]
        .iter()
        .take(3)
        .take_while(|c| c.is_ascii_alphanumeric())
        .count();
    if n >= 1 { &s[1 + n..] } else { s }
}

fn match_kv(part: &str) -> Option<(&'static str, &str)> {
    const KEYS: [&str; 9] = [
        "SKU", "ITEM", "P/N", "PN", "LOTE", "LOT", "BATCH", "QTY", "CANT",
    ];
    for k in KEYS {
        if part.len() > k.len()
            && part.is_char_boundary(k.len())
            && part[..k.len()].eq_ignore_ascii_case(k)
            && part.as_bytes().get(k.len()) == Some(&b':')
        {
            let rest = part[k.len() + 1..].trim_start_matches(is_js_ws);
            if rest.is_empty()
                || rest
                    .chars()
                    .any(|c| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
            {
                return None;
            }
            return Some((k, js_trim(rest)));
        }
    }
    None
}

fn first_str_field<'a>(obj: &'a serde_json::Map<String, Value>, keys: &[&str]) -> Option<&'a str> {
    for &k in keys {
        if let Some(v) = obj.get(k) {
            let truthy = match v {
                Value::Null => false,
                Value::Bool(b) => *b,
                Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
                Value::String(s) => !s.is_empty(),
                _ => true,
            };
            if truthy {
                return v.as_str().filter(|s| !s.is_empty());
            }
        }
    }
    None
}

fn first_qty_field(obj: &serde_json::Map<String, Value>) -> i64 {
    for k in ["qty", "quantity", "cantidad"] {
        if let Some(v) = obj.get(k) {
            match v {
                Value::Number(n) => {
                    if let Some(i) = n.as_i64()
                        && i > 0
                    {
                        return i;
                    }
                    if let Some(f) = n.as_f64()
                        && f != 0.0
                        && !f.is_nan()
                    {
                        return parse_pos_int(&crate::js::number_to_string(f));
                    }
                }
                Value::String(s) if !s.is_empty() => return parse_pos_int(s),
                _ => {}
            }
        }
    }
    0
}

fn summarize_str(raw: &str) -> Value {
    let mut total_lines: i64 = 0;
    let mut valid_count: i64 = 0;
    let mut gs1_count: i64 = 0;
    let mut multi_field_count: i64 = 0;
    let mut total_quantity: i64 = 0;
    let mut lot_count: i64 = 0;
    let mut seen_items: HashSet<Cow<'_, str>> = HashSet::with_capacity(256);

    for raw_line in raw.split('\n') {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let trimmed = js_trim(line);
        if trimmed.is_empty() {
            continue;
        }
        total_lines += 1;
        let input = strip_aim(trimmed);

        let mut is_gs1 = false;
        let mut is_multi_field = false;
        let mut item_code: Option<Cow<'_, str>> = None;
        let mut has_lot = false;
        let mut quantity: i64 = 0;

        // 1. JSON QR
        if input.starts_with('{')
            && input.ends_with('}')
            && let Ok(Value::Object(parsed)) = serde_json::from_str::<Value>(input)
        {
            is_multi_field = true;
            if let Some(s) =
                first_str_field(&parsed, &["sku", "item_code", "item", "part_number", "pn"])
            {
                item_code = Some(Cow::Owned(s.to_string()));
            }
            if first_str_field(&parsed, &["lot", "batch", "lote"]).is_some() {
                has_lot = true;
            }
            quantity = first_qty_field(&parsed);
        }

        // 2. GS1 con paréntesis
        if item_code.is_none() {
            let bytes = input.as_bytes();
            let (mut pos, mut found_paren) = (0usize, false);
            while pos < bytes.len() {
                if bytes[pos] == b'(' && pos + 4 <= bytes.len() && bytes[pos + 3] == b')' {
                    let ai = &input[pos + 1..pos + 3];
                    if matches!(ai, "01" | "10" | "17" | "21" | "30") {
                        let start = pos + 4;
                        let mut end = start;
                        while end < bytes.len() && bytes[end] != b'(' && bytes[end] != b')' {
                            end += 1;
                        }
                        if end > start {
                            found_paren = true;
                            let val = js_trim(&input[start..end]);
                            match ai {
                                "01" => {
                                    let stripped = val.trim_start_matches('0');
                                    item_code = if stripped.is_empty() {
                                        None
                                    } else {
                                        Some(Cow::Borrowed(stripped))
                                    };
                                }
                                "10" => has_lot = !val.is_empty(),
                                "30" => {
                                    let q = parse_pos_int(val);
                                    if q > 0 {
                                        quantity = q;
                                    }
                                }
                                _ => {}
                            }
                            pos = end;
                            continue;
                        }
                    }
                }
                pos += 1;
            }
            if found_paren {
                is_gs1 = true;
                is_multi_field = true;
            }
        }

        // 3. Delimitadores ASCII 29 / | / ; / tab
        if item_code.is_none() && !is_gs1 {
            let has_gs_or_pipe = input.contains('\x1D') || input.contains('|');
            let delim = if has_gs_or_pipe {
                Some('|')
            } else if input.contains(';') {
                Some(';')
            } else if input.contains('\t') {
                Some('\t')
            } else {
                None
            };
            if let Some(d) = delim {
                let mut parts: Vec<&str> = Vec::with_capacity(6);
                if has_gs_or_pipe {
                    for p in input.split(['\x1D', '|']) {
                        let t = js_trim(p);
                        if !t.is_empty() {
                            parts.push(t);
                        }
                    }
                } else {
                    for p in input.split(d) {
                        let t = js_trim(p);
                        if !t.is_empty() {
                            parts.push(t);
                        }
                    }
                }
                if parts.len() > 1 {
                    is_multi_field = true;
                    for &part in &parts {
                        if let Some((k, val)) = match_kv(part) {
                            match k {
                                "SKU" | "ITEM" | "PN" | "P/N" => {
                                    item_code = if val.is_empty() {
                                        None
                                    } else {
                                        Some(Cow::Borrowed(val))
                                    };
                                }
                                "LOT" | "LOTE" | "BATCH" => has_lot = !val.is_empty(),
                                "QTY" | "CANT" => {
                                    let q = parse_pos_int(val);
                                    if q > 0 {
                                        quantity = q;
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    if item_code.is_none() {
                        let stripped = parts[0].trim_start_matches('0');
                        if !stripped.is_empty() {
                            item_code = Some(Cow::Borrowed(stripped));
                        }
                        if parts.len() > 1 {
                            has_lot = true;
                        }
                        if let Some(&p2) = parts.get(2) {
                            let q = parse_pos_int(p2);
                            if q > 0 {
                                quantity = q;
                            }
                        }
                    }
                }
            }
        }

        // 4. QR delimitado por '#'
        if item_code.is_none() && !is_gs1 && input.contains('#') {
            let parts: Vec<&str> = input
                .split('#')
                .map(js_trim)
                .filter(|p| !p.is_empty())
                .collect();
            if !parts.is_empty() {
                is_multi_field = true;
                is_gs1 = true;
                let seg0 = parts[0];
                let extracted = if seg0.starts_with('+') {
                    let units: Vec<u16> = seg0.encode_utf16().collect();
                    let skip = if units.len() > 6 { 6 } else { 1 };
                    Cow::Owned(String::from_utf16_lossy(&units[skip.min(units.len())..]))
                } else {
                    Cow::Borrowed(seg0.trim_start_matches('0'))
                };
                if !extracted.is_empty() {
                    item_code = Some(extracted);
                }
                for &part in &parts[1..] {
                    if let Some(rest) = part.strip_prefix("10")
                        && !rest.is_empty()
                    {
                        has_lot = true;
                    } else if !part.starts_with("21") && !part.starts_with("422") && !has_lot {
                        has_lot = true;
                    }
                }
            }
        }

        // 5. Fallback GS1 crudo 01...
        if item_code.is_none() && !is_gs1 && input.starts_with("01") {
            let units: Vec<u16> = input.encode_utf16().collect();
            if units.len() >= 16 {
                is_gs1 = true;
                is_multi_field = true;
                let gtin = String::from_utf16_lossy(&units[2..16]);
                let stripped = gtin.trim_start_matches('0');
                if !stripped.is_empty() {
                    item_code = Some(Cow::Owned(stripped.to_string()));
                }
                let rem = String::from_utf16_lossy(&units[16..]);
                if let Some(lot_part) = rem.strip_prefix("10") {
                    let lot = lot_part.find("17").map_or(lot_part, |i| &lot_part[..i]);
                    if !lot.is_empty() {
                        has_lot = true;
                    }
                }
            }
        }

        if is_gs1 {
            gs1_count += 1;
        }
        if is_multi_field {
            multi_field_count += 1;
        }
        if let Some(code) = item_code {
            valid_count += 1;
            seen_items.insert(code);
        }
        if has_lot {
            lot_count += 1;
        }
        total_quantity += quantity;
    }

    json!({
        "totalLines": total_lines,
        "validCount": valid_count,
        "gs1Count": gs1_count,
        "multiFieldCount": multi_field_count,
        "totalQuantity": total_quantity,
        "uniqueItems": seen_items.len(),
        "lotCount": lot_count,
    })
}

/// Port of `summarizeGS1Batch` (`src/utils/gs1Batch/batchParser.js:6`).
pub fn summarize_gs1_batch(raw_batch_text: Value) -> Result<Value, String> {
    if let Value::String(ref s) = raw_batch_text
        && !s.is_empty()
    {
        return Ok(summarize_str(s));
    }
    if let Some(units) = crate::js::string_units(&raw_batch_text)
        && !units.is_empty()
    {
        return Ok(summarize_str(&String::from_utf16_lossy(&units)));
    }
    Ok(json!({
        "totalLines": 0,
        "validCount": 0,
        "gs1Count": 0,
        "multiFieldCount": 0,
        "totalQuantity": 0,
        "uniqueItems": 0,
        "lotCount": 0,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes_mixed_batch() {
        let batch = concat!(
            "{\"sku\":\"ITEM1\",\"lot\":\"L1\",\"qty\":10}\n",
            "(01)000012345(10)L2(30)5\n",
            "SKU:ABC|LOT:L3|QTY:7\n",
            "+Q3240SKU9#10L4#422CN\n",
            "010000000000009910L517261231\n",
            "PLAIN\n"
        );
        let out = summarize_gs1_batch(json!(batch)).expect("ok");
        assert_eq!(out["totalLines"], json!(6));
        assert_eq!(out["validCount"], json!(5));
        assert_eq!(out["gs1Count"], json!(3));
        assert_eq!(out["totalQuantity"], json!(22));
        assert_eq!(out["uniqueItems"], json!(5));
        assert_eq!(out["lotCount"], json!(5));
    }
}
