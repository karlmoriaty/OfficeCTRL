// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// A tolerant XML event scanner, sized for OOXML parts. It is not a general
// XML parser: it rejects nothing, skips comments/CDATA wrappers while keeping
// their text, and exposes the pieces the text extractor needs — element
// names (namespace prefixes intact), attributes, and character data with
// entities decoded.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Start {
        name: String,
        attrs: Vec<(String, String)>,
        self_closing: bool,
    },
    End {
        name: String,
    },
    Text(String),
}

impl Event {
    pub fn is_start(&self, local: &str) -> bool {
        matches!(self, Event::Start { name, .. } if local_name(name) == local)
    }

    pub fn is_end(&self, local: &str) -> bool {
        matches!(self, Event::End { name } if local_name(name) == local)
    }

    pub fn attr(&self, local: &str) -> Option<&str> {
        match self {
            Event::Start { attrs, .. } => attrs
                .iter()
                .find(|(name, _)| local_name(name) == local)
                .map(|(_, value)| value.as_str()),
            _ => None,
        }
    }
}

/// Element name without its namespace prefix (`w:t` → `t`).
pub fn local_name(name: &str) -> &str {
    match name.rfind(':') {
        Some(at) => &name[at + 1..],
        None => name,
    }
}

fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':')
}

pub fn scan(xml: &str) -> Vec<Event> {
    let bytes = xml.as_bytes();
    let mut events = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'<' {
            let start = i;
            while i < bytes.len() && bytes[i] != b'<' {
                i += 1;
            }
            let text = decode_entities(&xml[start..i]);
            if !text.is_empty() {
                events.push(Event::Text(text));
            }
            continue;
        }
        if xml[i..].starts_with("<!--") {
            i = find_after(xml, i + 4, "-->").unwrap_or(bytes.len());
        } else if xml[i..].starts_with("<![CDATA[") {
            let start = i + 9;
            let end = find_after(xml, start, "]]>").unwrap_or(bytes.len());
            let text = xml.get(start..end.saturating_sub(3)).unwrap_or("");
            if !text.is_empty() {
                events.push(Event::Text(text.to_string()));
            }
            i = end;
        } else if xml[i..].starts_with("<?") {
            i = find_after(xml, i + 2, "?>").unwrap_or(bytes.len());
        } else if xml[i..].starts_with("<!") {
            i = find_after(xml, i + 2, ">").unwrap_or(bytes.len());
        } else if xml[i..].starts_with("</") {
            let start = i + 2;
            let end = find_char(bytes, start, b'>').unwrap_or(bytes.len());
            events.push(Event::End {
                name: xml[start..end].trim().to_string(),
            });
            i = end + 1;
        } else {
            i = scan_start_tag(xml, i, &mut events);
        }
    }
    events
}

fn find_char(bytes: &[u8], from: usize, needle: u8) -> Option<usize> {
    bytes
        .get(from..)?
        .iter()
        .position(|&b| b == needle)
        .map(|p| p + from)
}

fn find_after(xml: &str, from: usize, needle: &str) -> Option<usize> {
    xml.get(from..)
        .and_then(|rest| rest.find(needle))
        .map(|p| p + from + needle.len())
}

fn scan_start_tag(xml: &str, at: usize, events: &mut Vec<Event>) -> usize {
    let bytes = xml.as_bytes();
    let mut i = at + 1;
    let name_start = i;
    while i < bytes.len() && is_name_byte(bytes[i]) {
        i += 1;
    }
    let name = xml[name_start..i].to_string();
    let mut attrs = Vec::new();
    let mut self_closing = false;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        if bytes[i] == b'>' {
            i += 1;
            break;
        }
        if bytes[i] == b'/' {
            self_closing = true;
            i += 1;
            continue;
        }
        let attr_start = i;
        while i < bytes.len() && is_name_byte(bytes[i]) {
            i += 1;
        }
        let attr_name = xml[attr_start..i].to_string();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            let quote = if i < bytes.len() { bytes[i] } else { b'"' };
            if quote == b'"' || quote == b'\'' {
                i += 1;
                let value_start = i;
                while i < bytes.len() && bytes[i] != quote {
                    i += 1;
                }
                let value = decode_entities(&xml[value_start..i.min(bytes.len())]);
                attrs.push((attr_name, value));
                if i < bytes.len() {
                    i += 1;
                }
            }
        } else if !attr_name.is_empty() {
            attrs.push((attr_name, String::new()));
        }
    }
    events.push(Event::Start {
        name,
        attrs,
        self_closing,
    });
    i
}

pub fn decode_entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let bytes = text.as_bytes();
    while i < bytes.len() {
        if bytes[i] != b'&' {
            let start = i;
            while i < bytes.len() && bytes[i] != b'&' {
                i += 1;
            }
            out.push_str(&text[start..i]);
            continue;
        }
        let semi = match find_char(bytes, i + 1, b';') {
            Some(pos) if pos - i <= 12 => pos,
            _ => {
                out.push('&');
                i += 1;
                continue;
            }
        };
        let entity = &text[i + 1..semi];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => decode_numeric(entity),
        };
        match decoded {
            Some(ch) => out.push(ch),
            None => out.push_str(&text[i..semi + 1]),
        }
        i = semi + 1;
    }
    out
}

fn decode_numeric(entity: &str) -> Option<char> {
    if let Some(hex) = entity
        .strip_prefix("#x")
        .or_else(|| entity.strip_prefix("#X"))
    {
        u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
    } else if let Some(dec) = entity.strip_prefix('#') {
        dec.parse::<u32>().ok().and_then(char::from_u32)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_elements_text_and_attributes() {
        let xml = r#"<?xml version="1.0"?><a:p xmlns:a="x"><a:t xml:space="preserve"> hi &amp; bye </a:t><a:br/></a:p>"#;
        let events = scan(xml);
        let p = events.iter().find(|e| e.is_start("p")).expect("p start");
        assert!(p.is_start("p"));
        let t = events.iter().find(|e| e.is_start("t")).expect("t start");
        assert_eq!(t.attr("space"), Some("preserve"));
        assert!(events
            .iter()
            .any(|e| matches!(e, Event::Text(t) if t == " hi & bye ")));
        assert!(events.iter().any(|e| matches!(
            e,
            Event::Start {
                self_closing: true,
                ..
            }
        )));
        assert!(events.last().unwrap().is_end("p"));
    }

    #[test]
    fn decodes_numeric_entities_and_cdata() {
        let events = scan("<t>&#65;&#x42;<![CDATA[<raw>]]></t>");
        assert_eq!(events[1], Event::Text("AB".into()));
        assert_eq!(events[2], Event::Text("<raw>".into()));
    }

    #[test]
    fn skips_comments_and_processing_instructions() {
        let events = scan("<a><!-- note --><?pi x?><b>ok</b></a>");
        assert_eq!(events.len(), 5);
        assert!(events[1].is_start("b"));
        assert_eq!(events[2], Event::Text("ok".into()));
        assert!(events[3].is_end("b"));
        assert!(events[4].is_end("a"));
    }

    #[test]
    fn handles_single_quoted_attributes() {
        let events = scan("<x target='ppt/slides/slide1.xml' mode='External'/>");
        assert_eq!(events[0].attr("target"), Some("ppt/slides/slide1.xml"));
        assert_eq!(events[0].attr("mode"), Some("External"));
    }
}
