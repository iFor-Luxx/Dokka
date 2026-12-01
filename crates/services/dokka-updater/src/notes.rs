//! Limpia las notas en markdown de GitHub para mostrarlas.

use dokka_model::NoteLine;

/// Tope para que la tarjeta no crezca sin límite.
const MAX_LINES: usize = 60;

/// Deja lo legible: encabezados de área, frases y viñetas escritas a mano.
///
/// Quita marcas de markdown, enlaces, emojis, separadores, la sección de
/// "Próximamente", las líneas de commits, "Cambios completos" y URLs sueltas.
/// Sin encabezados vacíos; las notas simples (párrafos o lista) salen igual.
pub fn release_notes(body: &str) -> Vec<NoteLine> {
    let mut out: Vec<NoteLine> = Vec::new();
    let mut skip_coming = false;

    for raw in body.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if is_separator(line) {
            continue;
        }
        if let Some((level, text)) = parse_heading(line) {
            let cleaned = clean_inline(text);
            if is_coming_soon(text) || is_coming_soon(&cleaned) {
                skip_coming = true;
                continue;
            }
            if cleaned.is_empty() {
                continue;
            }
            if level <= 2 {
                skip_coming = false;
                // "Qué incluye" solo ordena lo de abajo; no se muestra.
                if is_includes(&cleaned) {
                    continue;
                }
                out.push(NoteLine::Heading(cleaned));
            } else {
                if skip_coming {
                    continue;
                }
                out.push(NoteLine::Heading(cleaned));
            }
            if out.len() >= MAX_LINES {
                break;
            }
            continue;
        }
        if skip_coming {
            continue;
        }
        let lower = line.to_lowercase();
        if lower.contains("cambios completos") || lower.contains("full changelog") {
            continue;
        }
        if line.contains("/commit/") {
            continue;
        }
        if let Some(content) = strip_bullet(line) {
            if content.contains("/commit/") {
                continue;
            }
            if mentions_url(content) && looks_like_commit(content) {
                continue;
            }
            let cleaned = clean_inline(content);
            if cleaned.is_empty() || is_lone_url(&cleaned) || cleaned.contains("/commit/") {
                continue;
            }
            out.push(NoteLine::Item(cleaned));
        } else {
            let cleaned = clean_inline(line);
            if cleaned.is_empty() || is_lone_url(&cleaned) {
                continue;
            }
            out.push(NoteLine::Text(cleaned));
        }
        if out.len() >= MAX_LINES {
            break;
        }
    }

    prune_empty_headings(&mut out);
    out
}

fn parse_heading(line: &str) -> Option<(usize, &str)> {
    if !line.starts_with('#') {
        return None;
    }
    let level = line.bytes().take_while(|b| *b == b'#').count();
    let text = line[level..].trim();
    Some((level, text))
}

fn is_separator(line: &str) -> bool {
    let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    compact.len() >= 3
        && compact
            .chars()
            .all(|c| c == '-' || c == '*' || c == '_' || c == '~')
}

fn is_coming_soon(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.contains("ximamente") || lower.contains("coming soon")
}

fn is_includes(text: &str) -> bool {
    text.to_lowercase().contains("incluye")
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

fn mentions_url(text: &str) -> bool {
    text.contains("http://") || text.contains("https://")
}

fn looks_like_commit(text: &str) -> bool {
    const KINDS: [&str; 12] = [
        "feat", "fix", "chore", "docs", "style", "refactor", "perf", "test", "build", "ci",
        "revert", "merge",
    ];
    let Some(colon) = text.find(':') else {
        return false;
    };
    let mut head = text[..colon].trim().to_lowercase();
    if let Some(open) = head.find('(') {
        head.truncate(open);
        head = head.trim().to_string();
    }
    KINDS.contains(&head.as_str())
}

fn is_lone_url(text: &str) -> bool {
    let trimmed = text.trim().trim_start_matches('<').trim_end_matches('>');
    let url_like = trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("www.");
    url_like && !trimmed.contains(' ') && !trimmed.contains('\t')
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

/// Quita enlaces, marcas y emojis; deja una sola línea con espacios simples.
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
    trimmed.split_whitespace().collect::<Vec<_>>().join(" ")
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
