//! The Rust port of `src/utils/gs1/parser.js`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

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

fn is_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(o) => {
            if crate::js::is_undefined(v) {
                return false;
            }
            if let Some(n) = crate::js::as_number(v) {
                return n != 0.0 && !n.is_nan();
            }
            !(o.len() == 1
                && o.get("$utf16")
                    .and_then(Value::as_array)
                    .is_some_and(Vec::is_empty))
        }
    }
}

fn first_truthy(obj: &Map<String, Value>, keys: &[&str]) -> Value {
    keys.iter()
        .filter_map(|&k| obj.get(k))
        .find(|v| is_truthy(v))
        .cloned()
        .unwrap_or(Value::Null)
}

fn js_parse_int_10(s: &str) -> Option<f64> {
    let mut chars = s.trim_start_matches(is_js_ws).chars().peekable();
    let neg = match chars.peek().copied() {
        Some('-') => {
            chars.next();
            true
        }
        Some('+') => {
            chars.next();
            false
        }
        _ => false,
    };
    let (mut has_digit, mut acc) = (false, 0.0f64);
    for c in chars {
        let Some(d) = c.to_digit(10) else { break };
        has_digit = true;
        acc = acc * 10.0 + f64::from(d);
    }
    has_digit.then_some(if neg { -acc } else { acc })
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

fn utf16_sub(s: &str, start: usize, end: Option<usize>) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    let s_idx = start.min(units.len());
    let e_idx = end.unwrap_or(units.len()).min(units.len());
    let (a, b) = if s_idx <= e_idx {
        (s_idx, e_idx)
    } else {
        (e_idx, s_idx)
    };
    String::from_utf16_lossy(&units[a..b])
}

fn strip_aim_flag(s: &str) -> &str {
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

fn extract_http_pathname(input: &str) -> Option<String> {
    let rest = input
        .strip_prefix("http://")
        .or_else(|| input.strip_prefix("https://"))?;
    let auth_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..auth_end];
    if authority.is_empty() || authority.chars().any(|c| c.is_control() || c == ' ') {
        return None;
    }
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, hp)| hp);
    if host_port.is_empty() {
        return None;
    }
    if !host_port.starts_with('[')
        && let Some((host, port)) = host_port.rsplit_once(':')
        && (host.is_empty() || (!port.is_empty() && port.parse::<u16>().is_err()))
    {
        return None;
    }
    let after = &rest[auth_end..];
    match after.strip_prefix('/') {
        Some(p) => Some(format!("/{}", &p[..p.find(['?', '#']).unwrap_or(p.len())])),
        None => Some("/".to_string()),
    }
}

fn match_kv(part: &str) -> Option<(&'static str, &str)> {
    const KEYS: [&str; 10] = [
        "SKU", "ITEM", "P/N", "PN", "LOTE", "LOT", "BATCH", "QTY", "CANT", "EXP",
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

fn parse_str_barcode(raw_str: &str) -> Value {
    let input = strip_aim_flag(js_trim(raw_str));
    let mut res = Map::new();
    for (k, v) in [
        ("isGS1", Value::Bool(false)),
        ("isMultiField", Value::Bool(false)),
        ("gtin", Value::Null),
        ("itemCode", Value::Null),
        ("lotNumber", Value::Null),
        ("expirationDate", Value::Null),
        ("serialNumber", Value::Null),
        ("quantity", Value::Null),
        ("raw", Value::String(input.to_string())),
    ] {
        res.insert(k.to_string(), v);
    }

    // 1. JSON QR
    if input.starts_with('{')
        && input.ends_with('}')
        && let Ok(Value::Object(parsed)) = serde_json::from_str::<Value>(input)
    {
        res.insert("isMultiField".into(), Value::Bool(true));
        let item = first_truthy(&parsed, &["sku", "item_code", "item", "part_number", "pn"]);
        res.insert("itemCode".into(), item.clone());
        res.insert(
            "lotNumber".into(),
            first_truthy(&parsed, &["lot", "batch", "lote"]),
        );
        res.insert(
            "quantity".into(),
            first_truthy(&parsed, &["qty", "quantity", "cantidad"]),
        );
        res.insert(
            "expirationDate".into(),
            first_truthy(&parsed, &["exp", "expiration_date", "vencimiento"]),
        );
        if is_truthy(&item) {
            return Value::Object(res);
        }
    }

    // 2. GS1 Digital Link URL
    if input.starts_with("http://") || input.starts_with("https://") {
        res.insert("isMultiField".into(), Value::Bool(true));
        if let Some(pathname) = extract_http_pathname(input) {
            let parts: Vec<&str> = pathname.split('/').filter(|s| !s.is_empty()).collect();
            for [ai, val] in parts.as_chunks::<2>().0 {
                match *ai {
                    "01" => {
                        res.insert("gtin".into(), Value::String((*val).into()));
                        res.insert(
                            "itemCode".into(),
                            Value::String(val.trim_start_matches('0').into()),
                        );
                        res.insert("isGS1".into(), Value::Bool(true));
                    }
                    "10" => {
                        res.insert("lotNumber".into(), Value::String((*val).into()));
                    }
                    "17" => {
                        res.insert("expirationDate".into(), Value::String((*val).into()));
                    }
                    _ => {}
                }
            }
            if res.get("itemCode").is_some_and(is_truthy) {
                return Value::Object(res);
            }
        }
    }

    // 3. GS1 con paréntesis /\((01|10|17|21|30)\)([^\(\)]+)/g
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
                            res.insert("gtin".into(), Value::String(val.into()));
                            res.insert(
                                "itemCode".into(),
                                Value::String(val.trim_start_matches('0').into()),
                            );
                        }
                        "10" => {
                            res.insert("lotNumber".into(), Value::String(val.into()));
                        }
                        "17" => {
                            let exp = if utf16_len(val) == 6 {
                                format!(
                                    "20{}-{}-{}",
                                    utf16_sub(val, 0, Some(2)),
                                    utf16_sub(val, 2, Some(4)),
                                    utf16_sub(val, 4, Some(6))
                                )
                            } else {
                                val.to_string()
                            };
                            res.insert("expirationDate".into(), Value::String(exp));
                        }
                        "21" => {
                            res.insert("serialNumber".into(), Value::String(val.into()));
                        }
                        "30" => {
                            let q = js_parse_int_10(val)
                                .filter(|&n| n != 0.0)
                                .map_or(Value::Null, crate::js::number);
                            res.insert("quantity".into(), q);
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
        res.insert("isGS1".into(), Value::Bool(true));
        res.insert("isMultiField".into(), Value::Bool(true));
        return Value::Object(res);
    }

    // 4. ASCII 29 (\x1D) o | ; \t \n
    let gs_clean = if input.contains('\x1D') {
        std::borrow::Cow::Owned(input.replace('\x1D', "|"))
    } else {
        std::borrow::Cow::Borrowed(input)
    };
    if let Some(delim) = ['|', ';', '\t', '\n']
        .into_iter()
        .find(|&d| gs_clean.contains(d))
    {
        let parts: Vec<&str> = gs_clean
            .split(delim)
            .map(js_trim)
            .filter(|p| !p.is_empty())
            .collect();
        if parts.len() > 1 {
            res.insert("isMultiField".into(), Value::Bool(true));
            for &part in &parts {
                if let Some((k, val)) = match_kv(part) {
                    match k {
                        "SKU" | "ITEM" | "PN" | "P/N" => {
                            res.insert("itemCode".into(), Value::String(val.into()));
                        }
                        "LOT" | "LOTE" | "BATCH" => {
                            res.insert("lotNumber".into(), Value::String(val.into()));
                        }
                        "QTY" | "CANT" => {
                            let q = js_parse_int_10(val)
                                .filter(|&n| n != 0.0)
                                .map_or(Value::Null, crate::js::number);
                            res.insert("quantity".into(), q);
                        }
                        "EXP" => {
                            res.insert("expirationDate".into(), Value::String(val.into()));
                        }
                        _ => {}
                    }
                }
            }
            if res.get("itemCode").is_some_and(is_truthy) {
                return Value::Object(res);
            }
            res.insert(
                "itemCode".into(),
                Value::String(parts[0].trim_start_matches('0').into()),
            );
            if let Some(&p1) = parts.get(1) {
                res.insert("lotNumber".into(), Value::String(p1.into()));
            }
            if let Some(&p2) = parts.get(2)
                && let Some(n) = js_parse_int_10(p2)
            {
                res.insert("quantity".into(), crate::js::number(n));
            }
            return Value::Object(res);
        }
    }

    // 5. QR delimitado por '#'
    if input.contains('#') {
        let parts: Vec<&str> = input
            .split('#')
            .map(js_trim)
            .filter(|p| !p.is_empty())
            .collect();
        if !parts.is_empty() {
            res.insert("isMultiField".into(), Value::Bool(true));
            res.insert("isGS1".into(), Value::Bool(true));
            let seg0 = parts[0];
            let item = if seg0.starts_with('+') {
                utf16_sub(seg0, if utf16_len(seg0) > 6 { 6 } else { 1 }, None)
            } else {
                seg0.trim_start_matches('0').to_string()
            };
            res.insert("itemCode".into(), Value::String(item));
            for &part in &parts[1..] {
                if let Some(rest) = part.strip_prefix("10")
                    && !rest.is_empty()
                {
                    res.insert("lotNumber".into(), Value::String(rest.into()));
                } else if let Some(rest) = part.strip_prefix("21") {
                    let s = if rest.is_empty() { part } else { rest };
                    res.insert("serialNumber".into(), Value::String(s.into()));
                } else if let Some(rest) = part.strip_prefix("422") {
                    res.insert("countryOfOrigin".into(), Value::String(rest.into()));
                } else if !res.get("lotNumber").is_some_and(is_truthy) {
                    res.insert("lotNumber".into(), Value::String(part.into()));
                }
            }
            if res.get("itemCode").is_some_and(is_truthy) {
                return Value::Object(res);
            }
        }
    }

    // 6. Fallback: GS1 crudo sin paréntesis
    if utf16_len(input) >= 16 && input.starts_with("01") {
        res.insert("isGS1".into(), Value::Bool(true));
        res.insert("isMultiField".into(), Value::Bool(true));
        let gtin = utf16_sub(input, 2, Some(16));
        res.insert(
            "itemCode".into(),
            Value::String(gtin.trim_start_matches('0').into()),
        );
        res.insert("gtin".into(), Value::String(gtin));
        let rem = utf16_sub(input, 16, None);
        if let Some(lot_part) = rem.strip_prefix("10") {
            if let Some(idx) = lot_part.find("17") {
                res.insert("lotNumber".into(), Value::String(lot_part[..idx].into()));
                let exp_val = utf16_sub(&lot_part[idx + 2..], 0, Some(6));
                if utf16_len(&exp_val) == 6 {
                    let exp = format!(
                        "20{}-{}-{}",
                        utf16_sub(&exp_val, 0, Some(2)),
                        utf16_sub(&exp_val, 2, Some(4)),
                        utf16_sub(&exp_val, 4, Some(6))
                    );
                    res.insert("expirationDate".into(), Value::String(exp));
                }
            } else {
                res.insert("lotNumber".into(), Value::String(lot_part.into()));
            }
        }
    }

    Value::Object(res)
}

/// Port of `parseGS1Barcode` (`src/utils/gs1/parser.js:7`).
pub fn parse_gs1_barcode(raw_input: Value) -> Result<Value, String> {
    if let Value::String(ref s) = raw_input
        && !s.is_empty()
    {
        return Ok(parse_str_barcode(s));
    }
    if let Some(units) = crate::js::string_units(&raw_input)
        && !units.is_empty()
    {
        return Ok(parse_str_barcode(&String::from_utf16_lossy(&units)));
    }
    Ok(json!({ "isGS1": false, "isMultiField": false, "itemCode": null, "raw": raw_input }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_core_formats() {
        let j =
            parse_gs1_barcode(json!(r#"{"sku":"ITEM123","lot":"LOTE99","qty":10}"#)).expect("ok");
        assert_eq!(j["itemCode"], json!("ITEM123"));
        assert_eq!(j["quantity"], json!(10));

        let p = parse_gs1_barcode(json!("]Q3(01)00001234567890(10)BATCH42(17)280115")).expect("ok");
        assert_eq!(p["isGS1"], json!(true));
        assert_eq!(p["itemCode"], json!("1234567890"));
        assert_eq!(p["expirationDate"], json!("2028-01-15"));

        let h = parse_gs1_barcode(json!("+Q3240SKU778899#10LOTE55#21SER001#422CN")).expect("ok");
        assert_eq!(h["itemCode"], json!("SKU778899"));
        assert_eq!(h["countryOfOrigin"], json!("CN"));

        let e = parse_gs1_barcode(json!("")).expect("ok");
        assert_eq!(e["isGS1"], json!(false));
        assert_eq!(e["itemCode"], json!(null));
    }
}
