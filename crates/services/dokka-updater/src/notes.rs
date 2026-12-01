//! Limpia las notas en markdown de GitHub para mostrarlas.

use dokka_model::NoteLine;

/// Tope de seguridad para una descripción desmesurada.
const MAX_LINES: usize = 400;

/// Deja todo lo que dice la descripción de GitHub, sin las marcas de markdown.
///
/// Quita enlaces (queda su texto), direcciones sueltas (así desaparece la del
/// commit de cada línea), emojis, separadores y la línea de "Cambios completos".
/// Sin encabezados vacíos; las notas simples (párrafos o lista) salen igual.
pub fn release_notes(body: &str) -> Vec<NoteLine> {
    let mut out: Vec<NoteLine> = Vec::new();

    for raw in body.lines() {
        let line = raw.trim();
        if line.is_empty() || is_separator(line) {
            continue;
        }
        if let Some(text) = parse_heading(line) {
            let cleaned = clean_inline(text);
            if !cleaned.is_empty() {
                out.push(NoteLine::Heading(cleaned));
            }
        } else {
            let lower = line.to_lowercase();
            if lower.contains("cambios completos") || lower.contains("full changelog") {
                continue;
            }
            if let Some(content) = strip_bullet(line) {
                let cleaned = clean_inline(content);
                if !cleaned.is_empty() {
                    out.push(NoteLine::Item(cleaned));
                }
            } else {
                let cleaned = clean_inline(line);
                if !cleaned.is_empty() {
                    out.push(NoteLine::Text(cleaned));
                }
            }
        }
        if out.len() >= MAX_LINES {
            break;
        }
    }

    prune_empty_headings(&mut out);
    out
}

/// Texto de un encabezado "# …", si la línea lo es.
fn parse_heading(line: &str) -> Option<&str> {
    if !line.starts_with('#') {
        return None;
    }
    let level = line.bytes().take_while(|b| *b == b'#').count();
    Some(line[level..].trim())
}

fn is_separator(line: &str) -> bool {
    let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    compact.len() >= 3
        && compact
            .chars()
            .all(|c| c == '-' || c == '*' || c == '_' || c == '~')
}

/// "- ", "* ", "+ " o "1. "/"1) "; "*cursiva*" no es viñeta.
fn strip_bullet(line: &str) -> Option<&str> {
    for marker in ["- ", "* ", "+ "] {
        if let Some(rest) = line.strip_prefix(marker) {
            return Some(rest.trim());
        }
    }
    let digits = line.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 && digits < line.len() {
        let after = &line[digits..];
        if let Some(rest) = after
            .strip_prefix(". ")
            .or_else(|| after.strip_prefix(") "))
        {
            return Some(rest.trim());
        }
    }
    None
}

fn prune_empty_headings(out: &mut Vec<NoteLine>) {
    let mut i = 0;
    while i < out.len() {
        let is_heading = matches!(out[i], NoteLine::Heading(_));
        if is_heading {
            let next_is_heading = match out.get(i + 1) {
                None => true,
                Some(NoteLine::Heading(_)) => true,
                Some(_) => false,
            };
            if next_is_heading {
                out.remove(i);
                continue;
            }
        }
        i += 1;
    }
}

/// Quita enlaces, marcas, emojis y direcciones; deja una sola línea con
/// espacios simples.
fn clean_inline(raw: &str) -> String {
    let no_links = strip_links(raw);
    let mut kept = String::with_capacity(no_links.len());
    for ch in no_links.chars() {
        if ch == '*' || ch == '_' || ch == '`' || ch == '~' || ch == '#' {
            continue;
        }
        if is_emoji(ch) {
            continue;
        }
        kept.push(ch);
    }
    // El marcador de cita no aporta nada en la tarjeta.
    let trimmed = kept.trim().trim_start_matches('>').trim();
    capitalize(strip_commit_prefix(&strip_addresses(trimmed)))
}

/// Prefijos de commit que no deben verse en las novedades.
const COMMIT_KINDS: [&str; 11] = [
    "feat", "fix", "chore", "docs", "refactor", "perf", "style", "test", "build", "ci", "merge",
];

/// "feat: algo" o "fix(barra): algo" -> "algo".
fn strip_commit_prefix(text: &str) -> String {
    let Some(colon) = text.find(':') else {
        return text.to_string();
    };
    let head = &text[..colon];
    let kind = head.split('(').next().unwrap_or(head).trim_end_matches('!');
    let valid_scope = !head.contains('(') || head.ends_with(')') || head.ends_with(")!");
    if valid_scope && COMMIT_KINDS.contains(&kind.to_lowercase().as_str()) {
        return text[colon + 1..].trim().to_string();
    }
    text.to_string()
}

fn capitalize(text: String) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => text,
    }
}

/// Quita las direcciones web y el "in"/"en" que las introduce al final
/// ("feat: algo in https://…/commit/abc" -> "feat: algo").
fn strip_addresses(text: &str) -> String {
    let mut words: Vec<&str> = text
        .split_whitespace()
        .filter(|word| !is_address(word))
        .collect();
    if matches!(words.last(), Some(&"in") | Some(&"en")) {
        words.pop();
    }
    words.join(" ")
}

fn is_address(word: &str) -> bool {
    let bare = word.trim_matches(|c| matches!(c, '<' | '>' | '(' | ')'));
    bare.starts_with("http://") || bare.starts_with("https://") || bare.starts_with("www.")
}

/// "[texto](url)" -> "texto".
fn strip_links(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    loop {
        let Some(open) = rest.find('[') else {
            out.push_str(rest);
            break;
        };
        let Some(close_rel) = rest[open..].find(']') else {
            out.push_str(rest);
            break;
        };
        let close = open + close_rel;
        let after = close + 1;
        if after >= rest.len() || !rest[after..].starts_with('(') {
            out.push_str(&rest[..close + 1]);
            rest = &rest[close + 1..];
            continue;
        }
        let Some(paren_rel) = rest[after..].find(')') else {
            out.push_str(rest);
            break;
        };
        let paren = after + paren_rel;
        out.push_str(&rest[..open]);
        out.push_str(&rest[open + 1..close]);
        rest = &rest[paren + 1..];
    }
    out
}

fn is_emoji(ch: char) -> bool {
    matches!(
        ch,
        '\u{200D}' | '\u{FE00}'..='\u{FE0F}' | '\u{2600}'..='\u{27BF}' | '\u{2B00}'..='\u{2BFF}' | '\u{1F000}'..='\u{1FAFF}'
    )
}
