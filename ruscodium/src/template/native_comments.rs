//! Native LimeComment selection and Doxygen Markdown formatting.
use super::graph::{reference, Graph};
use pulldown_cmark::{BrokenLink, Event, LinkType, Options, Parser, Tag};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub(super) type RawComments = BTreeMap<String, Vec<(String, String)>>;
const LIMIT: usize = 1024 * 1024;
const DEPTH: usize = 128;

pub(super) fn import(graph: &Graph, raw: &Value) -> Result<RawComments, String> {
    let map = raw.as_object().ok_or("raw_comments must be an object")?;
    let comments: BTreeSet<_> = graph
        .nodes
        .iter()
        .filter(|(_, n)| n.class == "com.here.gluecodium.model.lime.LimeComment")
        .map(|(id, _)| id.as_str())
        .collect();
    if map.keys().map(String::as_str).collect::<BTreeSet<_>>() != comments {
        return Err("raw_comments must contain exactly every LimeComment id".into());
    }
    let mut result = RawComments::new();
    for (id, value) in map {
        let mut sections = Vec::new();
        for entry in value
            .as_array()
            .ok_or("raw comment sections must be an array")?
        {
            let pair = entry
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or("raw comment section must be a pair")?;
            let tag = pair[0].as_str().ok_or("raw comment tag must be a string")?;
            let text = pair[1]
                .as_str()
                .ok_or("raw comment text must be a string")?;
            if tag.len() > LIMIT || text.len() > LIMIT {
                return Err("raw comment size limit exceeded".into());
            }
            sections.push((tag.to_owned(), text.to_owned()));
        }
        result.insert(id.clone(), sections);
    }
    // Validate all placeholder edges, including unused entries.
    for id in result.keys() {
        let node = &graph.nodes[id];
        let placeholders = node
            .properties
            .get("placeholders")
            .and_then(Value::as_object)
            .ok_or("invalid comment placeholders")?;
        for target in placeholders.values() {
            let target = reference(target).ok_or("invalid comment placeholder reference")?;
            if !result.contains_key(target) {
                return Err("invalid comment placeholder target".into());
            }
        }
        for (tag, name) in &result[id] {
            if tag == "Placeholder" && !placeholders.contains_key(name) {
                return Err("missing comment placeholder".into());
            }
        }
    }
    fn check(
        id: &str,
        graph: &Graph,
        active: &mut BTreeSet<String>,
        heights: &mut BTreeMap<String, usize>,
    ) -> Result<usize, String> {
        if let Some(height) = heights.get(id) {
            return Ok(*height);
        }
        if active.len() >= DEPTH || !active.insert(id.into()) {
            return Err("cyclic or too deep comment placeholders".into());
        }
        let mut height = 1;
        for value in graph.nodes[id].properties["placeholders"]
            .as_object()
            .unwrap()
            .values()
        {
            height = height.max(1 + check(reference(value).unwrap(), graph, active, heights)?);
        }
        active.remove(id);
        if height > DEPTH {
            return Err("cyclic or too deep comment placeholders".into());
        }
        heights.insert(id.into(), height);
        Ok(height)
    }
    let mut heights = BTreeMap::new();
    for id in result.keys() {
        check(id, graph, &mut BTreeSet::new(), &mut heights)?;
    }
    Ok(result)
}

fn kotlin_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || ('\u{1c}'..='\u{1f}').contains(&c)
}
fn trim(s: &str) -> &str {
    s.trim_matches(kotlin_space)
}

/// Preserve Flexmark's block precedence in the CommonMark parse view. The
/// masked characters only affect parser decisions; offsets and rendered bytes
/// always refer to the original source.
fn commonmark_view(text: &str) -> std::borrow::Cow<'_, str> {
    fn container(prefix: &str) -> Option<(usize, usize)> {
        let mut rest = prefix.trim_start_matches([' ', '\t']);
        let mut quotes = 0;
        while let Some(after) = rest.strip_prefix('>') {
            quotes += 1;
            rest = after.trim_start_matches([' ', '\t']);
        }
        let marker = rest.trim();
        if marker.is_empty() {
            return Some((quotes, 0));
        }
        let digits = marker.bytes().take_while(u8::is_ascii_digit).count();
        let valid = matches!(marker, "-" | "+" | "*")
            || (digits > 0
                && digits + 1 == marker.len()
                && matches!(marker.as_bytes()[digits], b'.' | b')'));
        valid.then_some((quotes, marker.len() + 1))
    }
    fn content(line: &str, quotes: usize, item_indent: usize) -> Option<&str> {
        let mut rest = if quotes == 0 && item_indent > 0 {
            line
        } else {
            line.trim_start_matches([' ', '\t'])
        };
        for index in 0..quotes {
            rest = rest.strip_prefix('>')?;
            if index + 1 < quotes {
                rest = rest.trim_start_matches([' ', '\t']);
            } else if rest.starts_with([' ', '\t']) {
                rest = &rest[1..];
            }
        }
        if item_indent > 0 {
            // Tabs expand to four-column stops in CommonMark containers.
            let mut columns = 0usize;
            let mut consumed = 0;
            for ch in rest.chars() {
                if !matches!(ch, ' ' | '\t') || columns >= item_indent {
                    break;
                }
                columns = if ch == '\t' {
                    (columns / 4 + 1) * 4
                } else {
                    columns + 1
                };
                consumed += ch.len_utf8();
            }
            if columns < item_indent {
                return None;
            }
            rest = &rest[consumed..];
        }
        Some(rest.trim())
    }
    let mut view = std::borrow::Cow::Borrowed(text);
    loop {
        let rejected: Vec<_> = Parser::new(&view)
            .into_offset_iter()
            .filter_map(|(event, range)| {
                if !matches!(
                    event,
                    Event::Start(Tag::CodeBlock(pulldown_cmark::CodeBlockKind::Fenced(_)))
                ) || text.as_bytes().get(range.start) != Some(&b'~')
                {
                    return None;
                }
                let line = text[range.start..].split('\n').next().unwrap_or("");
                let opening = line.bytes().take_while(|b| *b == b'~').count();
                line[opening..].contains('~').then_some(range.start)
            })
            .collect();
        if rejected.is_empty() {
            break;
        }
        let masked = view.to_mut();
        for position in rejected {
            masked.replace_range(position..position + 1, "_");
        }
    }
    // Flexmark gives setext headings priority over reference definitions when
    // their lines form one uninterrupted paragraph. Pulldown consumes the
    // definition first, so mask its colon in the parsing view.
    let parser = Parser::new(&view);
    let mut delimiters = Vec::new();
    for (_, definition) in parser.reference_definitions().iter() {
        let range = definition.span.clone();
        let source = &text[range.clone()];
        if source.contains('\n') {
            continue;
        }
        let Some(delimiter) = source.find("]:") else {
            continue;
        };
        let line_start = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
        let Some((quotes, item_indent)) = container(&text[line_start..range.start]) else {
            continue;
        };
        let Some(end) = text[range.end..].find('\n') else {
            continue;
        };
        if !text[range.end..range.end + end].trim().is_empty() {
            continue;
        }
        let mut remaining = &text[range.end + end + 1..];
        while !remaining.is_empty() {
            let end = remaining.find('\n').unwrap_or(remaining.len());
            let Some(line) = content(&remaining[..end], quotes, item_indent) else {
                break;
            };
            if line.is_empty() {
                break;
            }
            if line.bytes().all(|b| b == b'=' || b == b'-')
                && line.bytes().all(|b| b == line.as_bytes()[0])
            {
                delimiters.push(range.start + delimiter + 1);
                break;
            }
            if line.starts_with(['#', '>', '`', '~', '<']) {
                break;
            }
            if end == remaining.len() {
                break;
            }
            remaining = &remaining[end + 1..];
        }
    }
    // A reference immediately following another reference in a block quote is
    // parsed by Flexmark as paragraph content. A blank quoted line starts a
    // fresh reference block; list-item references retain their own rules.
    let mut quote_ranges = Vec::new();
    let mut item_ranges = Vec::new();
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(Tag::BlockQuote(_)) => quote_ranges.push(range),
            Event::Start(Tag::Item) => item_ranges.push(range),
            _ => {}
        }
    }
    let mut quoted_continuations = Vec::new();
    for (_, definition) in parser.reference_definitions().iter() {
        let range = &definition.span;
        let line_start = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
        let Some((quotes, item_indent)) = container(&text[line_start..range.start]) else {
            continue;
        };
        if quotes == 0
            || item_indent != 0
            || !quote_ranges
                .iter()
                .any(|quote| quote.start <= range.start && range.end <= quote.end)
            || item_ranges
                .iter()
                .any(|item| item.start <= range.start && range.end <= item.end)
        {
            continue;
        }
        let Some(first_delimiter) = text[range.clone()].find("]:") else {
            continue;
        };
        if delimiters.contains(&(range.start + first_delimiter + 1)) {
            continue;
        }
        let Some(newline) = text[range.end..].find('\n') else {
            continue;
        };
        if !text[range.end..range.end + newline].trim().is_empty() {
            continue;
        }
        let mut at = range.end + newline + 1;
        while at < text.len() {
            let end = text[at..].find('\n').map_or(text.len(), |n| at + n);
            let line = &text[at..end];
            let Some(body) = content(line, quotes, 0) else {
                break;
            };
            let Some(after_open) = body.strip_prefix('[') else {
                break;
            };
            let Some((label, _)) = after_open.split_once("]:") else {
                break;
            };
            if label.is_empty() || parser.reference_definitions().get(label).is_none() {
                break;
            }
            let Some(offset) = line.find(body) else {
                break;
            };
            quoted_continuations.push(at + offset + 1 + label.len() + 1);
            if end == text.len() {
                break;
            }
            at = end + 1;
        }
    }
    delimiters.extend(quoted_continuations);
    if !delimiters.is_empty() {
        let masked = view.to_mut();
        for position in delimiters {
            masked.replace_range(position..position + 1, "!");
        }
    }
    view
}

pub(crate) fn selected(graph: &Graph, value: &Value) -> Result<Option<String>, String> {
    selected_for(graph, value, "Cpp")
}

pub(crate) fn selected_for(
    graph: &Graph,
    value: &Value,
    platform: &str,
) -> Result<Option<String>, String> {
    let Some(raw) = &graph.raw_comments else {
        return Ok(None);
    };
    let id = reference(value).ok_or("expected comment reference")?;
    fn expand(
        id: &str,
        graph: &Graph,
        raw: &RawComments,
        depth: usize,
        platform: &str,
        memo: &mut BTreeMap<String, String>,
    ) -> Result<String, String> {
        if depth >= DEPTH {
            return Err("comment placeholder depth exceeded".into());
        }
        if let Some(cached) = memo.get(id) {
            return Ok(cached.clone());
        }
        let mut out = String::new();
        let sections = raw.get(id).ok_or("missing raw comment")?;
        let placeholders = graph.nodes[id].properties["placeholders"]
            .as_object()
            .ok_or("invalid placeholders")?;
        for (tag, text) in sections {
            let part = if tag == "Placeholder" {
                let target = placeholders
                    .get(text)
                    .and_then(reference)
                    .ok_or("missing comment placeholder")?;
                expand(target, graph, raw, depth + 1, platform, memo)?
            } else if tag.is_empty() || tag == platform {
                text.clone()
            } else {
                continue;
            };
            if out.len().saturating_add(part.len()) > LIMIT {
                return Err("comment expansion size limit exceeded".into());
            }
            out.push_str(&part);
        }
        let result = trim(&out).to_owned();
        memo.insert(id.to_owned(), result.clone());
        Ok(result)
    }
    expand(id, graph, raw, 0, platform, &mut BTreeMap::new()).map(Some)
}

/// An unresolved documentation reference encountered while rendering.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct DocWarning {
    pub scope: String,
    pub message: String,
}

pub(crate) fn format(text: &str) -> Result<String, String> {
    format_with_references(text, "", &BTreeMap::new(), false)
}

pub(crate) fn format_with_references(
    text: &str,
    scope: &str,
    names: &BTreeMap<String, String>,
    werror: bool,
) -> Result<String, String> {
    format_with_diagnostics(text, scope, names, werror).map(|(text, _)| text)
}

/// Resolve links against the model and return warnings to the rendering caller.
pub(crate) fn format_with_diagnostics(
    text: &str,
    scope: &str,
    names: &BTreeMap<String, String>,
    werror: bool,
) -> Result<(String, Vec<DocWarning>), String> {
    let repaired = normalize_evolving_list_indents(trim(text));
    let text = repaired.as_ref();
    let view = commonmark_view(text);
    let path: Vec<_> = if scope.is_empty() {
        Vec::new()
    } else {
        scope.split('.').collect()
    };
    let mut replacements = Vec::new();
    let mut missing = Vec::new();
    let mut callback = |link: BrokenLink<'_>| {
        if link.span.start > 0 && text.as_bytes()[link.span.start - 1] == b'!' {
            return None;
        }
        let raw = link.reference.as_ref();
        let mut normalized = raw.replace(' ', "");
        if let Some((name, signature)) = normalized.split_once('(') {
            let signature = signature.replace('(', "");
            normalized = format!(
                "{}({}",
                name,
                signature
                    .split(',')
                    .map(|x| x.rsplit('.').next().unwrap_or(x))
                    .collect::<Vec<_>>()
                    .join(",")
            );
        }
        let target = (0..=path.len()).rev().find_map(|i| {
            let mut key = path[..i].join(".");
            if !key.is_empty() {
                key.push('.');
            }
            key.push_str(&normalized);
            names.get(&key)
        });
        if let Some(target) = target {
            let original = &text[link.span.clone()];
            let prefix = match link.link_type {
                LinkType::Reference | LinkType::ReferenceUnknown => original
                    .find("][")
                    .map(|i| &original[..i + 1])
                    .unwrap_or(""),
                _ => "",
            };
            replacements.push((link.span, format!("{prefix}{target}")));
            Some(("".into(), "".into()))
        } else {
            missing.push(raw.to_owned());
            None
        }
    };
    for _ in Parser::new_with_broken_link_callback(&view, Options::empty(), Some(&mut callback)) {}
    if werror && !missing.is_empty() {
        return Err(format!(
            "Failed to resolve documentation reference [{}]",
            missing[0]
        ));
    }
    let mut rewritten = text.to_owned();
    replacements.sort_by_key(|(range, _)| range.start);
    for (range, value) in replacements.into_iter().rev() {
        rewritten.replace_range(range, &value);
    }
    let reference_view = commonmark_view(&rewritten);
    let reference_labels: BTreeSet<String> = Parser::new(&reference_view)
        .reference_definitions()
        .iter()
        .map(|(label, _)| label.to_owned())
        .collect();
    let heading_specs = quoted_setext_specs(&rewritten);
    let atx_terminals = atx_quote_terminals(&rewritten);
    rewritten = normalize_comment_gaps(&normalize_block_boundaries(&rewritten));
    let quote_code_tail = quote_code_end_content(&rewritten);
    rewritten = normalize_refdefs(&normalize_quotes(&normalize_misc(&normalize_loose_lists(
        &normalize_blocks(&rewritten),
    ))));

    rewritten = normalize_quoted_item_boundaries(&normalize_nested_quotes(
        &normalize_list_leading_blocks(&rewritten),
    ));
    if let Some(tail) = quote_code_tail {
        let start = rewritten.rfind('\n').map_or(0, |n| n + 1);
        rewritten.replace_range(start.., &tail);
    }
    rewritten = normalize_quoted_setext(&rewritten, &heading_specs);
    rewritten = normalize_quote_pending_blocks(&rewritten, &reference_labels);
    rewritten = normalize_terminal_atx(&rewritten, &atx_terminals);
    rewritten = join_adjacent_nested_lists(&rewritten);
    let diagnostics = missing
        .into_iter()
        .map(|name| DocWarning {
            scope: scope.to_owned(),
            message: format!("Failed to resolve documentation reference [{name}]"),
        })
        .collect();
    Ok((trim(&rewritten).to_owned(), diagnostics))
}

/// Track quote ancestors whose pending prefix is popped by a terminal heading.
fn atx_quote_terminals(text: &str) -> Vec<usize> {
    let view = commonmark_view(text);
    let mut stack = Vec::new();
    let mut result = Vec::new();
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if matches!(tag, Tag::Heading { .. }) && text[range.clone()].starts_with('#') {
                    let count = stack
                        .iter()
                        .rev()
                        .take_while(|(_, end)| {
                            *end >= range.end
                                && text[range.end..*end]
                                    .chars()
                                    .all(|c| c.is_whitespace() || c == '>')
                        })
                        .filter(|(is_quote, _)| *is_quote)
                        .count();
                    result.push(count);
                }
                stack.push((matches!(tag, Tag::BlockQuote(_)), range.end));
            }
            Event::End(_) => {
                stack.pop();
            }
            _ => {}
        }
    }
    result
}

fn normalize_terminal_atx(text: &str, terminal: &[usize]) -> String {
    let view = commonmark_view(text);
    let headings = Parser::new(&view)
        .into_offset_iter()
        .filter_map(|(event, range)| {
            (matches!(event, Event::Start(Tag::Heading { .. }))
                && text[range.clone()].starts_with('#'))
            .then_some(range)
        });
    let mut edits = Vec::new();
    for (range, count) in headings.zip(terminal) {
        let start = text[..range.start].rfind('\n').map_or(0, |i| i + 1);
        let prefix = &text[start..range.start];
        for (offset, _) in prefix.rmatch_indices('>').take(*count) {
            edits.push((start + offset..start + offset + 1, " ".to_owned()));
        }
    }
    apply_edits(text, edits)
}

// Flexmark's setext closing-marker sequence includes enclosing quote prefixes.
fn quoted_setext_specs(text: &str) -> Vec<Option<(usize, Option<String>)>> {
    let view = commonmark_view(text);
    fn strip(s: &str) -> &str {
        let mut i = s.len() - s.trim_start_matches([' ', '\t']).len();
        while s.as_bytes().get(i) == Some(&b'>') {
            i += 1;
            while matches!(s.as_bytes().get(i), Some(b' ' | b'\t')) {
                i += 1;
            }
        }
        &s[i..]
    }
    enum Kind {
        Quote,
        Item(usize),
        Other,
    }
    struct Frame {
        kind: Kind,
        range: std::ops::Range<usize>,
    }
    let mut frames = Vec::<Frame>::new();
    let mut out = Vec::new();
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if matches!(tag, Tag::Heading { .. }) {
                    let raw = text[range.clone()].trim_end_matches('\n');
                    let mut lines = raw.rsplit('\n');
                    let last = lines.next().unwrap_or("");
                    let previous = lines.next();
                    let marker = strip(last).trim();
                    let is_setext = previous.is_some()
                        && !marker.is_empty()
                        && (marker.chars().all(|c| c == '=') || marker.chars().all(|c| c == '-'));
                    let has_quote = frames.iter().any(|f| matches!(f.kind, Kind::Quote));
                    if has_quote && is_setext {
                        let width = strip(previous.unwrap()).trim().encode_utf16().count();
                        let mut prefix = String::new();
                        let mut run = 0usize;
                        for frame in &frames {
                            match frame.kind {
                                Kind::Quote => run += 1,
                                Kind::Item(w) => {
                                    if run > 0 {
                                        prefix.push_str(&">".repeat(run));
                                        prefix.push(' ');
                                        run = 0;
                                    }
                                    prefix.push_str(&" ".repeat(w));
                                }
                                Kind::Other => {}
                            }
                        }
                        if run > 0 {
                            prefix.push_str(&">".repeat(run));
                            prefix.push(' ');
                        }
                        let mut changed = false;
                        for frame in frames.iter().rev() {
                            if frame.range.end < range.end
                                || !text[range.end..frame.range.end]
                                    .chars()
                                    .all(|c| c.is_whitespace() || c == '>')
                            {
                                break;
                            }
                            if matches!(frame.kind, Kind::Quote) {
                                if let Some(pos) = prefix.rfind('>') {
                                    prefix.replace_range(pos..pos + 1, " ");
                                    changed = true;
                                }
                            }
                        }
                        out.push(Some((width, changed.then_some(prefix))));
                    } else {
                        out.push(None);
                    }
                }
                let kind = match tag {
                    Tag::BlockQuote(_) => Kind::Quote,
                    Tag::Item => {
                        let tail = &text[range.start..];
                        let d = tail.bytes().take_while(u8::is_ascii_digit).count();
                        Kind::Item(if d > 0 { d + 2 } else { 2 })
                    }
                    _ => Kind::Other,
                };
                frames.push(Frame { kind, range });
            }
            Event::End(_) => {
                frames.pop();
            }
            _ => {}
        }
    }
    out
}
fn normalize_quoted_setext(text: &str, specs: &[Option<(usize, Option<String>)>]) -> String {
    let view = commonmark_view(text);
    let mut ordinal = 0;
    let mut edits = Vec::new();
    for (event, range) in Parser::new(&view).into_offset_iter() {
        if matches!(event, Event::Start(Tag::Heading { .. })) {
            if let Some(Some((width, terminal))) = specs.get(ordinal) {
                let end = text[..range.end].trim_end_matches('\n').len();
                let start = text[..end].rfind('\n').map_or(0, |n| n + 1);
                let line = &text[start..end];
                let marker = line
                    .char_indices()
                    .rev()
                    .take_while(|(_, c)| *c == '-' || *c == '=')
                    .last()
                    .map(|(i, _)| i);
                if let Some(marker) = marker {
                    let prefix = terminal
                        .clone()
                        .unwrap_or_else(|| line[..marker].to_owned());
                    edits.push((start..end, format!("{prefix}{}", ">".repeat(*width))));
                }
            }
            ordinal += 1;
        }
    }
    apply_edits(text, edits)
}

/// Flexmark keeps the current quote prefix on pending blank lines after a
/// reference or a terminal HTML block.
fn normalize_quote_pending_blocks(text: &str, original_references: &BTreeSet<String>) -> String {
    let view = commonmark_view(text);
    let mut quotes = Vec::new();
    let mut html = Vec::new();
    let mut stack = Vec::new();
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if matches!(tag, Tag::BlockQuote(_)) {
                    quotes.push(range.clone());
                }
                if matches!(tag, Tag::HtmlBlock)
                    && matches!(stack.last(), Some(pulldown_cmark::TagEnd::BlockQuote(_)))
                {
                    html.push(range.clone());
                }
                stack.push(tag.to_end());
            }
            Event::End(_) => {
                stack.pop();
            }
            _ => {}
        }
    }
    let mut edits = Vec::new();
    let parser = Parser::new(&view);
    let mut definitions: Vec<_> = parser
        .reference_definitions()
        .iter()
        .filter(|(label, _)| original_references.contains(*label))
        .map(|(_, definition)| definition.span.clone())
        .collect();
    definitions.sort_by_key(|range| range.start);
    for (index, range) in definitions.iter().enumerate() {
        if !quotes
            .iter()
            .any(|quote| quote.start <= range.start && range.end <= quote.end)
        {
            continue;
        }
        let line_start = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
        let prefix = text[line_start..range.start].trim_end();
        if !prefix.contains('>') || !prefix.chars().all(|c| matches!(c, '>' | ' ' | '\t')) {
            continue;
        }
        let end = text[range.end..]
            .find('\n')
            .map_or(text.len(), |n| range.end + n + 1);
        if let Some(next) = definitions.get(index + 1) {
            let same_quote = quotes
                .iter()
                .any(|quote| quote.start <= range.start && next.end <= quote.end);
            let next_line = text[..next.start].rfind('\n').map_or(0, |n| n + 1);
            if same_quote
                && end <= next_line
                && text[end..next_line]
                    .chars()
                    .all(|c| matches!(c, '>' | ' ' | '\t' | '\r' | '\n'))
            {
                if end < next_line {
                    edits.push((end..next_line, String::new()));
                }
                continue;
            }
        }
        if end == text.len() {
            edits.push((end..end, format!("\n{prefix}")));
        } else {
            let next_end = text[end..].find('\n').map_or(text.len(), |n| end + n);
            let next = &text[end..next_end];
            if next.trim() == prefix.trim() {
                continue;
            }
            if next.trim().is_empty() {
                edits.push((end..next_end, prefix.to_owned()));
            } else {
                edits.push((end..end, format!("{prefix}\n")));
            }
        }
    }
    for quote in &quotes {
        if quote.end >= text.len()
            || !html
                .iter()
                .any(|block| block.end == quote.end && block.start >= quote.start)
        {
            continue;
        }
        let line_start = text[..quote.start].rfind('\n').map_or(0, |n| n + 1);
        let marker = text[line_start..]
            .chars()
            .take_while(|c| matches!(c, '>' | ' ' | '\t'))
            .collect::<String>();
        let marker = marker.trim_end();
        if !marker.contains('>') {
            continue;
        }
        if text[quote.end..].starts_with('\n') {
            edits.push((quote.end..quote.end + 1, format!("{marker}\n")));
        }
    }
    apply_edits(text, edits)
}

fn normalize_block_boundaries(input: &str) -> String {
    let mut rewritten = input.to_owned();
    let view = commonmark_view(&rewritten);
    let mut boundaries = Vec::new();
    let mut html_starts = BTreeSet::new();
    let mut depth = 0usize;
    let mut previous_list = false;
    let definitions: Vec<_> = Parser::new(&view)
        .reference_definitions()
        .iter()
        .map(|(_, def)| def.span.clone())
        .collect();
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                let immediately_after_definition = definitions.iter().any(|definition| {
                    definition.end <= range.start
                        && rewritten[definition.end..range.start].trim().is_empty()
                        && rewritten[definition.end..range.start].matches('\n').count() == 1
                });
                if depth == 0 && previous_list && matches!(tag, Tag::List(_)) {
                    boundaries.push(range.start);
                }
                if depth == 0
                    && matches!(
                        tag,
                        Tag::Heading { .. }
                            | Tag::CodeBlock(pulldown_cmark::CodeBlockKind::Fenced(_))
                            | Tag::BlockQuote(_)
                    )
                {
                    if !immediately_after_definition || !matches!(tag, Tag::Heading { .. }) {
                        boundaries.push(range.start);
                    }
                    boundaries.push(range.end);
                }
                if depth == 0 && matches!(tag, Tag::Paragraph) && immediately_after_definition {
                    boundaries.push(range.start);
                }
                if depth == 0 && matches!(tag, Tag::HtmlBlock) {
                    let line_start = rewritten[..range.start].rfind('\n').map_or(0, |n| n + 1);
                    if line_start > 0 && !rewritten[..line_start].ends_with("\n\n") {
                        boundaries.push(range.start);
                        html_starts.insert(range.start);
                    }
                    let html = rewritten[range.clone()].trim_end().to_ascii_lowercase();
                    if ["</pre>", "</script>", "</style>", "?>", "]]>"]
                        .iter()
                        .any(|end| html.ends_with(end))
                    {
                        boundaries.push(range.end);
                    }
                }
                if depth == 0 {
                    previous_list = false;
                }
                depth += 1;
            }
            Event::End(tag) => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    previous_list = matches!(tag, pulldown_cmark::TagEnd::List(_));
                }
            }
            Event::Rule if depth == 0 => {
                previous_list = false;
                boundaries.push(range.start);
                boundaries.push(range.end);
            }
            _ => {}
        }
    }
    boundaries.sort_unstable();
    boundaries.dedup();
    for pos in boundaries.into_iter().rev() {
        let line_start = rewritten[..pos].rfind('\n').map_or(0, |n| n + 1);
        let before_pos = if rewritten[line_start..pos]
            .trim_matches([' ', '\t'])
            .is_empty()
        {
            line_start
        } else {
            pos
        };
        let before = rewritten[..before_pos].trim_end_matches('\n').len();
        let after = if html_starts.contains(&pos) && before_pos < pos {
            before_pos
        } else {
            pos + rewritten[pos..].len() - rewritten[pos..].trim_start_matches('\n').len()
        };
        if before > 0 && after < rewritten.len() {
            rewritten.replace_range(before..after, "\n\n");
        }
    }
    rewritten
}

/// HTML comments are emitted without a trailing blank-line request; the
/// following paragraph or list resumes on the next line.
fn normalize_comment_gaps(text: &str) -> String {
    let view = commonmark_view(text);
    let mut depth = 0usize;
    let mut previous_comment = None;
    let mut edits = Vec::new();
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if depth == 0 {
                    if matches!(tag, Tag::Paragraph | Tag::List(_)) {
                        if let Some(end) = previous_comment {
                            let start = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
                            if end <= start && text[end..start].trim().is_empty() {
                                edits.push((end..start, String::new()));
                            }
                        }
                    }
                    previous_comment = if matches!(tag, Tag::HtmlBlock)
                        && text[range.clone()].trim_start().starts_with("<!--")
                    {
                        Some(range.end)
                    } else {
                        None
                    };
                }
                depth += 1;
            }
            Event::End(_) => depth = depth.saturating_sub(1),
            Event::Rule if depth == 0 => previous_comment = None,
            _ => {}
        }
    }
    apply_edits(text, edits)
}

// Preserve block boundaries at their containing quote depth inside list items.
fn normalize_quoted_item_boundaries(text: &str) -> String {
    let view = commonmark_view(text);
    use pulldown_cmark::TagEnd;
    enum PrefixFrame {
        Quote(usize),
        Item(usize),
        Other,
    }
    struct Item {
        start: usize,
        has_content: bool,
    }
    fn prefix(frames: &[PrefixFrame]) -> String {
        let mut out = String::new();
        let mut pending = 0usize;
        for frame in frames {
            match frame {
                PrefixFrame::Quote(_) => pending += 1,
                PrefixFrame::Item(width) => {
                    if pending > 0 {
                        out.push_str(&">".repeat(pending));
                        out.push(' ');
                        pending = 0;
                    }
                    out.push_str(&" ".repeat(*width));
                }
                PrefixFrame::Other => {}
            }
        }
        if pending > 0 {
            out.push_str(&">".repeat(pending));
        }
        out.trim_end().to_owned()
    }
    fn blank(line: &str) -> bool {
        line.chars().all(|c| matches!(c, '>' | ' ' | '\t' | '\r'))
    }
    let mut stack = Vec::<TagEnd>::new();
    let mut frames = Vec::<PrefixFrame>::new();
    let mut items = Vec::<Item>::new();
    let mut edits = Vec::new();
    let mut headings = Vec::new();
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if matches!(tag, Tag::Heading { .. })
                    && matches!(stack.last(), Some(TagEnd::BlockQuote(_)))
                    && frames
                        .iter()
                        .any(|frame| matches!(frame, PrefixFrame::Item(_)))
                {
                    let start = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
                    let previous = text[..start]
                        .trim_end_matches('\n')
                        .rsplit('\n')
                        .next()
                        .unwrap_or("");
                    let continuing_quote = frames
                        .iter()
                        .rev()
                        .find_map(|frame| match frame {
                            PrefixFrame::Quote(position) => Some(*position < start),
                            _ => None,
                        })
                        .unwrap_or(false);
                    if start > 0 && continuing_quote && !blank(previous) {
                        let marker = prefix(&frames);
                        edits.push((start..start, format!("{marker}\n")));
                    }
                }
                if matches!(tag, Tag::Item) {
                    items.push(Item {
                        start: range.start,
                        has_content: false,
                    });
                } else if stack.last() == Some(&TagEnd::Item) {
                    if let Some(item) = items.last_mut() {
                        let before_prefix = prefix(&frames);
                        if before_prefix.contains('>')
                            && item.has_content
                            && matches!(
                                tag,
                                Tag::BlockQuote(_) | Tag::Heading { .. } | Tag::CodeBlock(_)
                            )
                        {
                            let start = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
                            if start > item.start {
                                let before = text[..start]
                                    .trim_end_matches('\n')
                                    .rsplit('\n')
                                    .next()
                                    .unwrap_or("");
                                if !blank(before) {
                                    edits.push((start..start, format!("{before_prefix}\n")));
                                }
                            }
                        }
                        if before_prefix.contains('>') && matches!(tag, Tag::Heading { .. }) {
                            headings.push((range.end, before_prefix));
                        }
                        item.has_content = true;
                    }
                }
                let frame = match &tag {
                    Tag::BlockQuote(_) => PrefixFrame::Quote(range.start),
                    Tag::Item => {
                        let tail = &text[range.start..];
                        let digits = tail.bytes().take_while(u8::is_ascii_digit).count();
                        PrefixFrame::Item(if digits > 0 { digits + 2 } else { 2 })
                    }
                    _ => PrefixFrame::Other,
                };
                frames.push(frame);
                stack.push(tag.to_end());
            }
            Event::Text(_) if stack.last() == Some(&TagEnd::Item) => {
                if let Some(item) = items.last_mut() {
                    item.has_content = true;
                }
            }
            Event::End(tag) => {
                if matches!(tag, TagEnd::Item) {
                    items.pop();
                }
                stack.pop();
                frames.pop();
            }
            _ => {}
        }
    }
    for (end, marker) in headings {
        if end < text.len() {
            let next = text[end..].split('\n').next().unwrap_or("");
            if !blank(next) {
                edits.push((end..end, format!("{marker}\n")));
            }
        }
    }
    apply_edits(text, edits)
}

/// Keep quote markers and sibling blocks inside their containing list item.
fn normalize_nested_quotes(text: &str) -> String {
    let view = commonmark_view(text);
    use pulldown_cmark::TagEnd;
    let mut stack = Vec::new();
    let mut items: Vec<bool> = Vec::new();
    let mut edits = Vec::new();
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                match tag {
                    Tag::Item => items.push(false),
                    Tag::BlockQuote(_) if stack.last() == Some(&TagEnd::Item) => {
                        if let Some(last_quote) = items.last_mut() {
                            *last_quote = true;
                        }
                        let before_end = text[..range.end].trim_end_matches('\n').len();
                        let line_start = text[..before_end].rfind('\n').map_or(0, |n| n + 1);
                        if text[line_start..before_end].trim() == ">" {
                            let replacement = if range.end < text.len() { "\n" } else { "" };
                            edits.push((line_start..range.end, replacement.into()));
                        }
                    }
                    Tag::CodeBlock(_) if stack.last() == Some(&TagEnd::Item) => {
                        if let Some(last_quote) = items.last_mut() {
                            if *last_quote {
                                let line_start =
                                    text[..range.start].rfind('\n').map_or(0, |n| n + 1);
                                if line_start > 0 && !text[..line_start].ends_with("\n\n") {
                                    edits.push((line_start..line_start, "\n".into()));
                                }
                            }
                            *last_quote = false;
                        }
                    }
                    _ => {}
                }
                stack.push(tag.to_end());
            }
            Event::End(tag) => {
                if matches!(tag, TagEnd::Item) {
                    items.pop();
                }
                stack.pop();
            }
            Event::Text(_) if stack.last() == Some(&TagEnd::Item) => {
                if let Some(last_quote) = items.last_mut() {
                    *last_quote = false;
                }
            }
            _ => {}
        }
    }
    apply_edits(text, edits)
}

/// Flexmark emits the final line of a terminal quoted indented code block
/// without its quote prefix. Preserve the parser's decoded code indentation.
fn quote_code_end_content(text: &str) -> Option<String> {
    let view = commonmark_view(text);
    use pulldown_cmark::{CodeBlockKind, TagEnd};
    enum Frame {
        Quote,
        Item(usize),
        Other,
    }
    let mut stack = Vec::<Frame>::new();
    let mut candidate: Option<(std::ops::Range<usize>, String, usize)> = None;
    let mut result = None;
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if matches!(tag, Tag::CodeBlock(CodeBlockKind::Indented))
                    && stack.iter().any(|f| matches!(f, Frame::Quote))
                {
                    let mut width = 0;
                    let mut in_quote_run = false;
                    for frame in &stack {
                        match frame {
                            Frame::Quote => {
                                width += 1;
                                in_quote_run = true;
                            }
                            Frame::Item(item_width) => {
                                if in_quote_run {
                                    width += 1;
                                    in_quote_run = false;
                                }
                                width += item_width;
                            }
                            Frame::Other => {}
                        }
                    }
                    if in_quote_run {
                        width += 1;
                    }
                    candidate = Some((range.clone(), String::new(), width));
                }
                let frame = match tag {
                    Tag::BlockQuote(_) => Frame::Quote,
                    Tag::Item => {
                        let tail = &text[range.start..];
                        let digits = tail.bytes().take_while(u8::is_ascii_digit).count();
                        Frame::Item(if digits > 0 { digits + 2 } else { 2 })
                    }
                    _ => Frame::Other,
                };
                stack.push(frame);
            }
            Event::Text(value) => {
                if let Some((_, contents, _)) = candidate.as_mut() {
                    contents.push_str(&value);
                }
            }
            Event::End(tag) => {
                if matches!(tag, TagEnd::CodeBlock) {
                    if let Some((range, contents, width)) = candidate.take() {
                        if range.end == text.len() {
                            if let Some(last) = contents.lines().last() {
                                result = Some(format!("{}{last}", " ".repeat(width)));
                            }
                        }
                    }
                }
                stack.pop();
            }
            _ => {}
        }
    }
    result
}

/// Put a leading block on its own line inside a list item, and join a simple
/// continuation paragraph to an otherwise empty marker.
fn normalize_list_leading_blocks(text: &str) -> String {
    let view = commonmark_view(text);
    use pulldown_cmark::{CodeBlockKind, TagEnd};
    struct Item {
        marker_end: usize,
        indent: usize,
        quote_prefix: String,
        first: bool,
    }
    let mut multi_quotes = BTreeMap::<usize, usize>::new();
    let mut leading_headings = BTreeMap::<usize, usize>::new();
    let mut path = Vec::<TagEnd>::new();
    let mut active_quotes = Vec::<(usize, Vec<(TagEnd, std::ops::Range<usize>)>)>::new();
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if matches!(path.last(), Some(TagEnd::BlockQuote(_))) {
                    if let Some((_, children)) = active_quotes.last_mut() {
                        children.push((tag.to_end(), range.clone()));
                    }
                }
                if matches!(tag, Tag::BlockQuote(_)) {
                    active_quotes.push((range.start, Vec::new()));
                }
                path.push(tag.to_end());
            }
            Event::End(tag) => {
                if matches!(tag, TagEnd::BlockQuote(_)) {
                    if let Some((start, children)) = active_quotes.pop() {
                        if let Some((kind, first)) = children.first() {
                            if matches!(kind, TagEnd::Heading(_)) {
                                leading_headings.insert(start, first.start);
                            } else if matches!(kind, TagEnd::BlockQuote(_)) {
                                if let Some(inner) = leading_headings.get(&first.start) {
                                    leading_headings.insert(start, *inner);
                                }
                            }
                        }
                        if children.len() > 1 {
                            let (first_kind, first) = &children[0];
                            let (second_kind, second) = &children[1];
                            let trailing_blank = text[first.end..second.start].contains('\n');
                            if !(*first_kind == TagEnd::Paragraph
                                && matches!(second_kind, TagEnd::List(_))
                                && !trailing_blank)
                            {
                                multi_quotes.insert(start, first.start);
                            }
                        }
                    }
                }
                path.pop();
            }
            _ => {}
        }
    }
    let mut stack = Vec::new();
    let mut items: Vec<Option<Item>> = Vec::new();
    let mut edits = Vec::new();
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if matches!(tag, Tag::Item) {
                    let line_start = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
                    let prefix = &text[line_start..range.start];
                    let quoted = prefix.contains('>')
                        && prefix.chars().all(|c| matches!(c, '>' | ' ' | '\t'));
                    let candidate = if prefix.trim().is_empty() || quoted {
                        let line_end = text[range.start..]
                            .find('\n')
                            .map_or(text.len(), |n| range.start + n);
                        let line = if quoted {
                            &text[range.start..line_end]
                        } else {
                            &text[line_start..line_end]
                        };
                        let base = if quoted { range.start } else { line_start };
                        let leading = line.len() - line.trim_start_matches([' ', '\t']).len();
                        let tail = &line[leading..];
                        let digits = tail.bytes().take_while(u8::is_ascii_digit).count();
                        let marker_len = if tail.starts_with(['-', '+', '*']) {
                            1
                        } else if digits > 0
                            && matches!(tail.as_bytes().get(digits), Some(b'.' | b')'))
                        {
                            digits + 1
                        } else {
                            0
                        };
                        (marker_len > 0).then_some(Item {
                            marker_end: base + leading + marker_len,
                            indent: leading + marker_len + 1,
                            quote_prefix: if quoted {
                                prefix.to_owned()
                            } else {
                                String::new()
                            },
                            first: true,
                        })
                    } else {
                        None
                    };
                    items.push(candidate);
                } else if stack.last() == Some(&TagEnd::Item) {
                    if let Some(Some(item)) = items.last_mut() {
                        if item.first {
                            item.first = false;
                            let block_indent = match &tag {
                                Tag::CodeBlock(CodeBlockKind::Indented) => Some(item.indent + 4),
                                Tag::CodeBlock(_) | Tag::Heading { .. } | Tag::HtmlBlock => {
                                    Some(item.indent)
                                }
                                _ => None,
                            };
                            if let Some(&first) = multi_quotes
                                .get(&range.start)
                                .or_else(|| leading_headings.get(&range.start))
                                .filter(|_| matches!(tag, Tag::BlockQuote(_)))
                            {
                                let gap = &text[item.marker_end..first];
                                if !gap.contains('\n') {
                                    let count = gap.chars().filter(|c| *c == '>').count();
                                    let first_prefix = if count > 0
                                        && gap.chars().all(|c| matches!(c, '>' | ' ' | '\t'))
                                    {
                                        format!(" {}", "> ".repeat(count))
                                    } else {
                                        gap.to_owned()
                                    };
                                    let content_prefix = format!(
                                        "{}{}{}",
                                        item.quote_prefix,
                                        " ".repeat(item.indent),
                                        ">".repeat(count.max(1))
                                    );
                                    edits.push((
                                        item.marker_end..first,
                                        format!(
                                            "{first_prefix}\n{content_prefix}\n{content_prefix} "
                                        ),
                                    ));
                                }
                            }
                            if range.start >= item.marker_end {
                                let gap = &text[item.marker_end..range.start];
                                if gap.trim().is_empty() {
                                    if let Some(indent) = block_indent {
                                        let extra = if matches!(
                                            tag,
                                            Tag::CodeBlock(CodeBlockKind::Indented)
                                        ) {
                                            text[range.start..range.end]
                                                .bytes()
                                                .take_while(|b| *b == b' ')
                                                .count()
                                        } else {
                                            0
                                        };
                                        edits.push((
                                            item.marker_end..range.start + extra,
                                            if item.quote_prefix.is_empty() {
                                                format!(" \n\n{}", " ".repeat(indent))
                                            } else {
                                                format!(
                                                    " \n{}\n{}{}",
                                                    item.quote_prefix.trim_end(),
                                                    item.quote_prefix,
                                                    " ".repeat(indent)
                                                )
                                            },
                                        ));
                                        if matches!(tag, Tag::Heading { .. } | Tag::HtmlBlock)
                                            && range.end < text.len()
                                            && !text[range.end..].starts_with('\n')
                                        {
                                            let separator = if item.quote_prefix.is_empty() {
                                                "\n".to_owned()
                                            } else {
                                                format!("{}\n", item.quote_prefix.trim_end())
                                            };
                                            edits.push((range.end..range.end, separator));
                                        }
                                    } else if matches!(tag, Tag::Paragraph)
                                        && gap.matches('\n').count() == 1
                                    {
                                        edits.push((item.marker_end..range.start, " ".into()));
                                    }
                                }
                            }
                        }
                    }
                }
                stack.push(tag.to_end());
            }
            Event::Text(_) if stack.last() == Some(&TagEnd::Item) => {
                if let Some(Some(item)) = items.last_mut() {
                    if item.first && range.start >= item.marker_end {
                        item.first = false;
                        let gap = &text[item.marker_end..range.start];
                        if gap.trim().is_empty() && gap.matches('\n').count() == 1 {
                            edits.push((item.marker_end..range.start, " ".into()));
                        }
                    }
                }
            }
            Event::Rule if stack.last() == Some(&TagEnd::Item) => {
                if let Some(Some(item)) = items.last_mut() {
                    if item.first && range.start >= item.marker_end {
                        item.first = false;
                        let gap = &text[item.marker_end..range.start];
                        if gap.trim().is_empty() {
                            edits.push((
                                item.marker_end..range.start,
                                format!(" \n\n{}", " ".repeat(item.indent)),
                            ));
                        }
                    }
                }
            }
            Event::End(tag) => {
                if matches!(tag, TagEnd::Item) {
                    items.pop();
                }
                stack.pop();
            }
            _ => {}
        }
    }
    apply_edits(text, edits)
}

fn normalize_evolving_list_indents(text: &str) -> std::borrow::Cow<'_, str> {
    #[derive(Clone, Copy)]
    struct Marker {
        // Byte columns for space-indented lines. Tab-indented lines stay with
        // the normal parser and formatter.
        quote_end: usize,
        quotes: usize,
        indent: usize,
        content: usize,
        ordered: bool,
    }

    fn marker(line: &str) -> Option<Marker> {
        let b = line.as_bytes();
        let mut quote_end = 0;
        let mut quotes = 0;
        loop {
            let spaces = b[quote_end..]
                .iter()
                .take(3)
                .take_while(|c| **c == b' ')
                .count();
            let marker = quote_end + spaces;
            if b.get(marker) != Some(&b'>') {
                break;
            }
            quotes += 1;
            quote_end = marker + 1 + usize::from(b.get(marker + 1) == Some(&b' '));
        }
        let indent = b[quote_end..].iter().take_while(|c| **c == b' ').count();
        let at = quote_end + indent;
        let digits = b[at..].iter().take_while(|c| c.is_ascii_digit()).count();
        let delimiter = *b.get(at + digits)?;
        let valid = if digits == 0 {
            b"-+*".contains(&delimiter)
        } else {
            digits <= 9 && b".)".contains(&delimiter)
        };
        if !valid {
            return None;
        }
        let after = at + digits + 1;
        let spaces = b[after..].iter().take_while(|c| **c == b' ').count();
        if spaces == 0 || after + spaces == b.len() {
            return None;
        }
        let padding = if spaces > 4 { 1 } else { spaces };
        Some(Marker {
            quote_end,
            quotes,
            indent,
            content: indent + digits + 1 + padding,
            ordered: digits != 0,
        })
    }

    if !text
        .lines()
        .any(|line| marker(line).is_some_and(|m| m.indent >= 4))
    {
        return std::borrow::Cow::Borrowed(text);
    }

    let view = commonmark_view(text);
    let mut item_ranges = BTreeMap::new();
    let mut protected = Vec::new();
    let mut container_items = Vec::<Option<Marker>>::new();
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(
                Tag::CodeBlock(pulldown_cmark::CodeBlockKind::Fenced(_)) | Tag::HtmlBlock,
            ) => protected.push(range),
            Event::Start(Tag::Item) => {
                let start = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
                let end = text[start..].find('\n').map_or(text.len(), |n| start + n);
                let parsed = marker(&text[start..end])
                    .filter(|p| start + p.quote_end + p.indent >= range.start);
                if let Some(parsed) = parsed {
                    let base = container_items
                        .iter()
                        .rev()
                        .flatten()
                        .find(|parent| parent.quotes == parsed.quotes)
                        .map_or(0, |parent| parent.content);
                    item_ranges.insert(start, (range.end, base));
                }
                container_items.push(parsed);
            }
            Event::End(pulldown_cmark::TagEnd::Item) => {
                container_items.pop();
            }
            _ => {}
        }
    }

    let mut previous = None::<(Marker, usize, usize)>;
    let mut at = 0;
    let mut edits = Vec::new();
    for line in text.split_inclusive('\n') {
        if protected
            .iter()
            .any(|range| range.start < at + line.len() && at < range.end)
        {
            at += line.len();
            continue;
        }
        let body = line.trim_end_matches('\n');
        let current = marker(body);
        if let (Some((prior, end, base)), Some(next)) = (previous, current) {
            if next.indent >= base + 4
                && next.indent < prior.content
                && next.quotes == prior.quotes
                && next.ordered == prior.ordered
            {
                let start = at + next.quote_end;
                edits.push((start..start + next.indent, " ".repeat(base + 3)));
                previous = Some((next, end, base));
            } else if let Some(&(end, base)) = item_ranges.get(&at) {
                previous = Some((next, end, base));
            } else if at >= end {
                previous = None;
            }
        } else if let Some(&(end, base)) = item_ranges.get(&at) {
            previous = current.map(|m| (m, end, base));
        } else if previous.is_some_and(|(_, end, _)| at >= end) && !body.trim().is_empty() {
            previous = None;
        }
        at += line.len();
    }

    if edits.is_empty() {
        std::borrow::Cow::Borrowed(text)
    } else {
        std::borrow::Cow::Owned(apply_edits(text, edits))
    }
}

fn normalize_blocks(text: &str) -> String {
    let view = commonmark_view(text);
    struct List {
        indent: usize,
        next: Option<u64>,
        width: usize,
    }
    struct Item {
        range: std::ops::Range<usize>,
        line_start: usize,
        original_indent: usize,
        output_indent: usize,
        in_quote: bool,
    }
    let mut quote_depth = 0usize;
    let mut lists: Vec<List> = Vec::new();
    let mut items: Vec<Item> = Vec::new();
    let mut edits: Vec<(std::ops::Range<usize>, String)> = Vec::new();
    let inline_code: Vec<_> = Parser::new(&view)
        .into_offset_iter()
        .filter_map(|(e, r)| matches!(e, Event::Code(_)).then_some(r))
        .collect();
    let mut marker_lines_with_indented_code = BTreeSet::new();
    let mut item_stack = Vec::new();
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(Tag::Item) => item_stack.push(range.start),
            Event::End(pulldown_cmark::TagEnd::Item) => {
                item_stack.pop();
            }
            Event::Start(Tag::CodeBlock(pulldown_cmark::CodeBlockKind::Indented)) => {
                if let Some(start) = item_stack.last() {
                    if !text[*start..range.start].contains('\n') {
                        marker_lines_with_indented_code
                            .insert(text[..*start].rfind('\n').map_or(0, |n| n + 1));
                    }
                }
            }
            _ => {}
        }
    }
    let mut code_blocks = Vec::new();
    let mut indented: Option<(std::ops::Range<usize>, String)> = None;
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(pulldown_cmark::CodeBlockKind::Indented)) => {
                indented = Some((range, String::new()));
            }
            Event::Start(Tag::CodeBlock(pulldown_cmark::CodeBlockKind::Fenced(_))) => {
                code_blocks.push((range, None));
            }
            Event::Text(content) => {
                if let Some((_, text)) = indented.as_mut() {
                    text.push_str(&content);
                }
            }
            Event::End(pulldown_cmark::TagEnd::CodeBlock) => {
                if let Some((range, content)) = indented.take() {
                    let leading = content
                        .lines()
                        .filter(|line| !line.trim().is_empty())
                        .map(|line| line.bytes().take_while(|b| *b == b' ').count())
                        .min()
                        .unwrap_or(0);
                    code_blocks.push((range, Some(leading)));
                }
            }
            _ => {}
        }
    }
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(Tag::Paragraph) if lists.is_empty() && quote_depth == 0 => {
                let start = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
                let mut line_start = start;
                for line in text[start..range.end].split_inclusive('\n') {
                    let body = line.strip_suffix('\n').unwrap_or(line);
                    let left = body.len() - body.trim_start_matches([' ', '\t']).len();
                    if !body.trim().is_empty() && !body[left..].starts_with('>') {
                        let after_open_bracket = line_start > 0
                            && text[..line_start]
                                .trim_end_matches('\n')
                                .rsplit('\n')
                                .next()
                                == Some("[")
                            && body[left..].starts_with(']');
                        if left > 0
                            && !after_open_bracket
                            && !inline_code
                                .iter()
                                .any(|r| r.start < line_start + left && line_start < r.end)
                        {
                            edits.push((line_start..line_start + left, String::new()));
                        }
                        let trailing = body.len() - body.trim_end_matches(' ').len();
                        if trailing == 1
                            && !inline_code.iter().any(|r| {
                                r.start < line_start + body.len()
                                    && line_start + body.len() - 1 < r.end
                            })
                        {
                            edits.push((
                                line_start + body.len() - 1..line_start + body.len(),
                                String::new(),
                            ));
                        }
                    }
                    line_start += line.len();
                }
            }
            Event::Start(Tag::List(first)) => {
                let indent = lists.last().map_or(0, |l| l.indent + l.width);
                lists.push(List {
                    indent,
                    next: first,
                    width: 2,
                });
            }
            Event::End(pulldown_cmark::TagEnd::List(_)) => {
                lists.pop();
            }
            Event::Start(Tag::Item) => {
                let line_start = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
                let nested_on_line = !text[line_start..range.start].trim().is_empty();
                let start = if nested_on_line {
                    range.start
                } else {
                    line_start
                };
                let line_end = text[range.start..]
                    .find('\n')
                    .map_or(text.len(), |n| range.start + n);
                let line = &text[start..line_end];
                let leading = line.len() - line.trim_start_matches([' ', '\t']).len();
                let tail = &line[leading..];
                let marker_len = if tail.starts_with(['-', '+', '*']) {
                    1
                } else {
                    let digits = tail.bytes().take_while(u8::is_ascii_digit).count();
                    if digits > 0 && matches!(tail.as_bytes().get(digits), Some(b'.' | b')')) {
                        digits + 1
                    } else {
                        0
                    }
                };
                if marker_len == 0 {
                    continue;
                }
                let after = &tail[marker_len..];
                let spaces = after.len() - after.trim_start_matches([' ', '\t']).len();
                if let Some(list) = lists.last_mut() {
                    let marker = if let Some(number) = list.next.as_mut() {
                        let m = format!("{}{}", *number, tail.as_bytes()[marker_len - 1] as char);
                        *number += 1;
                        m
                    } else {
                        tail[..marker_len].to_owned()
                    };
                    list.width = marker.len() + 1;
                    let suffix = " ";
                    let original_indent = text[line_start..start + leading + marker_len + spaces]
                        .chars()
                        .fold(0, |col, ch| {
                            if ch == '\t' {
                                (col / 4 + 1) * 4
                            } else {
                                col + 1
                            }
                        })
                        + usize::from(spaces == 0);
                    items.push(Item {
                        range: range.clone(),
                        line_start,
                        original_indent,
                        output_indent: list.indent + list.width,
                        in_quote: quote_depth > 0,
                    });
                    let indent = if nested_on_line {
                        String::new()
                    } else {
                        " ".repeat(list.indent)
                    };
                    if !marker_lines_with_indented_code.contains(&line_start) {
                        edits.push((
                            start..start + leading + marker_len + spaces,
                            format!("{indent}{marker}{suffix}"),
                        ));
                    }
                }
            }
            Event::Start(Tag::BlockQuote(_)) if !lists.is_empty() => {
                quote_depth += 1;
                let start = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
                if start > 0
                    && text[start..range.start].trim().is_empty()
                    && !text[..start].ends_with("\n\n")
                {
                    edits.push((start..start, "\n".into()));
                }
            }
            Event::Start(Tag::BlockQuote(_)) => quote_depth += 1,
            Event::End(pulldown_cmark::TagEnd::BlockQuote(_)) => {
                quote_depth = quote_depth.saturating_sub(1)
            }
            _ => {}
        }
    }
    let item_lines: BTreeSet<_> = items.iter().map(|x| x.line_start).collect();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if !item_lines.contains(&at) && !line.trim().is_empty() {
            if let Some(item) = items
                .iter()
                .filter(|x| x.line_start < at && at < x.range.end)
                .max_by_key(|x| x.range.start)
            {
                if item.in_quote {
                    at += line.len();
                    continue;
                }
                let count = line
                    .bytes()
                    .take_while(|b| *b == b' ' || *b == b'\t')
                    .count();
                let original = line[..count].chars().fold(0usize, |col, ch| {
                    if ch == '\t' {
                        (col / 4 + 1) * 4
                    } else {
                        col + 1
                    }
                });
                let block = code_blocks
                    .iter()
                    .find(|(r, _)| r.start < at + line.len() && at < r.end);
                let output = match block {
                    Some((_, Some(extra))) => {
                        item.output_indent
                            + 4
                            + original.saturating_sub(item.original_indent + 4 + extra)
                    }
                    Some((_, None)) => {
                        original.saturating_sub(item.original_indent) + item.output_indent
                    }
                    None => item.output_indent,
                };
                if line[..count] != " ".repeat(output)
                    && !inline_code
                        .iter()
                        .any(|r| r.start < at + count && at < r.end)
                {
                    edits.push((at..at + count, " ".repeat(output)));
                }
            }
        }
        at += line.len();
    }
    apply_edits(text, edits)
}

fn apply_edits(text: &str, mut edits: Vec<(std::ops::Range<usize>, String)>) -> String {
    edits.sort_by_key(|(r, _)| (r.start, r.end));
    let mut result = text.to_owned();
    for (range, value) in edits.into_iter().rev() {
        result.replace_range(range, &value);
    }
    result
}

fn normalize_refdefs(text: &str) -> String {
    let view = commonmark_view(text);
    let parser = Parser::new(&view);
    let mut edits = Vec::new();
    for (_, definition) in parser.reference_definitions().iter() {
        let range = definition.span.clone();
        let line_start = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
        if !text[line_start..range.start]
            .trim_matches([' ', '\t'])
            .is_empty()
        {
            continue;
        }
        let mut at = range.start;
        for (index, line) in text[range.clone()].split_inclusive('\n').enumerate() {
            if index > 0 {
                let leading = line.len() - line.trim_start_matches([' ', '\t']).len();
                if leading > 0 {
                    edits.push((at..at + leading, String::new()));
                }
            }
            at += line.len();
        }
        let last = &text[range.clone()];
        let trailing = last.len() - last.trim_end_matches([' ', '\t']).len();
        if trailing > 0 {
            edits.push((range.end - trailing..range.end, String::new()));
        }
        let after = &text[range.end..];
        let trailing = after
            .bytes()
            .take_while(|b| *b == b' ' || *b == b'\t')
            .count();
        if trailing > 0
            && (range.end + trailing == text.len() || after[trailing..].starts_with('\n'))
        {
            edits.push((range.end..range.end + trailing, String::new()));
        }
    }
    // Flexmark groups consecutive reference definitions, including repeated
    // labels. Pulldown's reference map keeps only the first definition.
    let protected: Vec<_> = Parser::new(&view)
        .into_offset_iter()
        .filter_map(|(event, range)| {
            matches!(event, Event::Start(Tag::CodeBlock(_) | Tag::HtmlBlock)).then_some(range)
        })
        .collect();
    let mut at = 0;
    let mut previous: Option<usize> = None;
    for line in text.split_inclusive('\n') {
        let body = line.trim();
        if body.is_empty() {
            at += line.len();
            continue;
        }
        let label = body.strip_prefix('[').and_then(|s| s.split_once("]:"));
        let definition = !protected
            .iter()
            .any(|range| range.start <= at && at < range.end)
            && label.is_some_and(|(name, _)| parser.reference_definitions().get(name).is_some());
        if definition {
            if let Some(end) = previous {
                if text[end..at].matches('\n').count() > 1 {
                    edits.push((end..at, "\n".into()));
                }
            }
            previous = Some(at + line.trim_end_matches('\n').len());
        } else {
            previous = None;
        }
        at += line.len();
    }
    apply_edits(text, edits)
}
/// Reproduce Flexmark's separation of loose list items and nested lists.
fn join_adjacent_nested_lists(text: &str) -> String {
    use pulldown_cmark::TagEnd;
    enum Child {
        Other,
        TightList,
    }
    struct Frame {
        tag: TagEnd,
        loose: bool,
        last_child: Child,
    }
    let mut frames = Vec::<Frame>::new();
    let mut edits = Vec::new();
    let view = commonmark_view(text);
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                let end = tag.to_end();
                if let Some(parent) = frames.last_mut() {
                    if matches!(end, TagEnd::List(_))
                        && parent.tag == TagEnd::Item
                        && matches!(parent.last_child, Child::TightList)
                    {
                        let line = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
                        let trimmed = text[..line].trim_end_matches('\n').len();
                        if trimmed + 1 < line {
                            edits.push((trimmed + 1..line, String::new()));
                        }
                    }
                    parent.last_child = Child::Other;
                }
                if matches!(end, TagEnd::Paragraph)
                    && frames.last().is_some_and(|p| p.tag == TagEnd::Item)
                    && frames.len() >= 2
                {
                    let list = frames.len() - 2;
                    frames[list].loose = true;
                }
                frames.push(Frame {
                    tag: end,
                    loose: false,
                    last_child: Child::Other,
                });
            }
            Event::End(tag) => {
                if let Some(frame) = frames.pop() {
                    if matches!(tag, TagEnd::List(_)) && !frame.loose {
                        if let Some(parent) = frames.last_mut() {
                            parent.last_child = Child::TightList;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    apply_edits(text, edits)
}

fn normalize_loose_lists(text: &str) -> String {
    let view = commonmark_view(text);
    use pulldown_cmark::TagEnd;
    #[derive(Default)]
    struct Item {
        start: usize,
        nested: Vec<usize>,
        ends_in_list: bool,
        loose_child: bool,
    }
    #[derive(Default)]
    struct List {
        loose: bool,
        nested: bool,
        items: Vec<Item>,
    }
    let mut stack = Vec::new();
    let mut active: Vec<List> = Vec::new();
    let mut lists = Vec::new();
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                match &tag {
                    Tag::List(_) => {
                        if stack.last() == Some(&TagEnd::Item) {
                            if let Some(parent) = active.last_mut() {
                                parent.nested = true;
                                if let Some(item) = parent.items.last_mut() {
                                    item.nested
                                        .push(text[..range.start].rfind('\n').map_or(0, |n| n + 1));
                                    item.ends_in_list = true;
                                }
                            }
                        }
                        active.push(List::default());
                    }
                    Tag::Item => {
                        if let Some(list) = active.last_mut() {
                            list.items.push(Item {
                                start: text[..range.start].rfind('\n').map_or(0, |n| n + 1),
                                ..Item::default()
                            });
                        }
                    }
                    Tag::Paragraph if stack.last() == Some(&TagEnd::Item) => {
                        if let Some(list) = active.last_mut() {
                            list.loose = true;
                            if let Some(item) = list.items.last_mut() {
                                item.ends_in_list = false;
                            }
                        }
                    }
                    Tag::BlockQuote(_) | Tag::CodeBlock(_) | Tag::HtmlBlock
                        if stack.last() == Some(&TagEnd::Item) =>
                    {
                        if let Some(list) = active.last_mut() {
                            list.nested = true;
                            if let Some(item) = list.items.last_mut() {
                                item.ends_in_list = false;
                            }
                        }
                    }
                    _ => {}
                }
                stack.push(tag.to_end());
            }
            Event::Text(_) if stack.last() == Some(&TagEnd::Item) => {
                if let Some(item) = active.last_mut().and_then(|list| list.items.last_mut()) {
                    item.ends_in_list = false;
                }
            }
            Event::End(tag) => {
                if matches!(tag, TagEnd::List(_)) {
                    if let Some(list) = active.pop() {
                        if let Some(item) =
                            active.last_mut().and_then(|parent| parent.items.last_mut())
                        {
                            if item.ends_in_list {
                                item.loose_child |= list.loose;
                            }
                        }
                        lists.push(list);
                    }
                }
                stack.pop();
            }
            _ => {}
        }
    }
    let mut insertions = BTreeSet::new();
    let mut removals = BTreeSet::new();
    for list in lists {
        if list.loose && list.nested {
            for item in &list.items {
                for &position in &item.nested {
                    if position > item.start && !text[..position].ends_with("\n\n") {
                        insertions.insert(position);
                    }
                }
            }
        }
        for pair in list.items.windows(2) {
            let (before, after) = (&pair[0], &pair[1]);
            let position = after.start;
            if position == 0 {
                continue;
            }
            if list.loose && before.ends_in_list && !before.loose_child {
                let start = text[..position].trim_end_matches('\n').len();
                if position - start > 1 {
                    removals.insert((start, position));
                }
            } else if ((list.loose
                && (!list.nested || list.items.iter().any(|item| !item.nested.is_empty())))
                || before.loose_child)
                && !text[..position].ends_with("\n\n")
                && !text[..position]
                    .trim_end_matches('\n')
                    .rsplit('\n')
                    .next()
                    .is_some_and(|line| {
                        line.contains('>')
                            && line.chars().all(|c| matches!(c, '>' | ' ' | '\t' | '\r'))
                    })
            {
                insertions.insert(position);
            }
        }
    }
    let mut edits: Vec<_> = removals
        .into_iter()
        .map(|(start, end)| (start..end, "\n".into()))
        .collect();
    edits.extend(insertions.into_iter().map(|pos| (pos..pos, "\n".into())));
    apply_edits(text, edits)
}

fn normalize_misc(text: &str) -> String {
    let view = commonmark_view(text);
    use pulldown_cmark::CodeBlockKind;
    let mut edits: Vec<(std::ops::Range<usize>, String)> = Vec::new();
    let mut protected = Vec::new();
    let mut indented_code = Vec::new();
    let mut quotes = Vec::new();
    let mut quoted_items = Vec::new();
    let mut quote_depth = 0usize;
    let mut list_depth = 0usize;
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(Tag::List(_)) => list_depth += 1,
            Event::End(pulldown_cmark::TagEnd::List(_)) => {
                list_depth = list_depth.saturating_sub(1);
            }
            Event::Start(Tag::Item) if quote_depth > 0 => quoted_items.push(range),
            Event::Start(Tag::BlockQuote(_)) => {
                if quote_depth == 0 {
                    quotes.push(range);
                }
                quote_depth += 1;
            }
            Event::End(pulldown_cmark::TagEnd::BlockQuote(_)) => {
                quote_depth = quote_depth.saturating_sub(1)
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                protected.push(range.clone());
                if matches!(kind, CodeBlockKind::Indented) && list_depth == 0 && quote_depth == 0 {
                    indented_code.push(range.clone());
                    let block = &text[range.clone()];
                    let extra = block.bytes().take_while(|b| *b == b' ').count();
                    if extra > 0 {
                        let mut at = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
                        for line in text[at..range.end].split_inclusive('\n') {
                            if !line.trim().is_empty() {
                                let leading = line.bytes().take_while(|b| *b == b' ').count();
                                let remove = extra.min(leading.saturating_sub(4));
                                if remove > 0 {
                                    edits.push((at..at + remove, String::new()));
                                }
                            }
                            at += line.len();
                        }
                    }
                }
                if matches!(kind, CodeBlockKind::Fenced(_)) && list_depth == 0 {
                    let block = &text[range.clone()];
                    let lines: Vec<_> = block.split_inclusive('\n').collect();
                    let line_start = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
                    if !lines.is_empty()
                        && text[line_start..range.start]
                            .trim_matches([' ', '\t'])
                            .is_empty()
                        && lines[0].trim_start().starts_with(['`', '~'])
                    {
                        let open = lines[0].trim_end_matches('\n');
                        let spaces = open.len() - open.trim_start_matches(' ').len();
                        let ch = open.as_bytes()[spaces];
                        let marker_len = open[spaces..].bytes().take_while(|b| *b == ch).count();
                        let marker = (ch as char).to_string().repeat(marker_len);
                        let info = &open[spaces + marker_len..];
                        let info_spaces = info.len() - info.trim_start_matches([' ', '\t']).len();
                        if spaces + info_spaces > 0 {
                            edits.push((
                                range.start..range.start + spaces + marker_len + info_spaces,
                                marker.clone(),
                            ));
                        }
                        let last = lines.last().unwrap().trim_end_matches('\n');
                        let last_trim = last.trim_start_matches(' ');
                        let indentation = last.len() - last_trim.len();
                        let fence_len = last_trim.bytes().take_while(|b| *b == ch).count();
                        let closed = lines.len() > 1
                            && indentation <= 3
                            && fence_len >= marker_len
                            && last_trim[fence_len..].trim().is_empty();
                        let content_end = lines.len() - usize::from(closed);
                        let content = &lines[1..content_end];
                        let indent = content
                            .iter()
                            .filter(|line| !line.trim().is_empty())
                            .map(|line| line.bytes().take_while(|c| *c == b' ').count())
                            .min()
                            .unwrap_or(0);
                        if indent > 0 {
                            let mut at = range.start + lines[0].len();
                            for line in content {
                                let count =
                                    line.bytes().take_while(|c| *c == b' ').count().min(indent);
                                if count > 0 {
                                    edits.push((at..at + count, String::new()));
                                }
                                at += line.len();
                            }
                        }
                        if closed {
                            let at = range.end - lines.last().unwrap().len();
                            edits.push((at..at + last.len(), marker));
                        } else {
                            let prefix = if block.ends_with('\n') { "" } else { "\n" };
                            let suffix = if range.end < text.len() { "\n" } else { "" };
                            edits.push((range.end..range.end, format!("{prefix}{marker}{suffix}")));
                        }
                    }
                }
            }
            Event::Start(Tag::HtmlBlock) => {
                protected.push(range.clone());
                let html = &text[range.clone()];
                if html.starts_with("<!--") {
                    let mut at = range.start;
                    for (index, line) in html.split_inclusive('\n').enumerate() {
                        if index > 0 {
                            let leading = line.len() - line.trim_start_matches([' ', '\t']).len();
                            if leading > 0 {
                                edits.push((at..at + leading, String::new()));
                            }
                        }
                        if let Some(close) = line.find("-->") {
                            let end = line.trim_end_matches('\n').len();
                            if close + 3 < end {
                                let replace = line[..end]
                                    .char_indices()
                                    .rev()
                                    .nth(2)
                                    .map(|(i, _)| i)
                                    .unwrap_or(0);
                                edits.push((at + replace..at + end, "-->".into()));
                            }
                        }
                        at += line.len();
                    }
                }
            }
            Event::Start(
                Tag::Link {
                    link_type: LinkType::Inline,
                    ..
                }
                | Tag::Image {
                    link_type: LinkType::Inline,
                    ..
                },
            ) => {
                let source = &text[range.clone()];
                if (source.starts_with('[') || source.starts_with("![")) && source.ends_with(')') {
                    if let Some(split) = source.find("](") {
                        let image = source.starts_with('!');
                        let label = source[usize::from(image) + 1..split]
                            .trim_matches([' ', '\t', '\n', '\r']);
                        let inner = source[split + 2..source.len() - 1]
                            .trim_matches([' ', '\t', '\n', '\r']);
                        let mut parts = inner.splitn(2, [' ', '\t', '\n', '\r']);
                        let url = parts.next().unwrap_or("");
                        let suffix = parts
                            .next()
                            .map(|s| s.trim_start_matches([' ', '\t', '\n', '\r']))
                            .filter(|s| !s.is_empty());
                        let image_prefix = if image { "!" } else { "" };
                        let extra_angle = if image && url.starts_with('<') {
                            "<"
                        } else {
                            ""
                        };
                        let formatted = match suffix {
                            Some(suffix) => {
                                format!("{image_prefix}[{label}]({extra_angle}{url} {suffix})")
                            }
                            None => format!("{image_prefix}[{label}]({extra_angle}{url})"),
                        };
                        if formatted != source {
                            edits.push((range, formatted));
                        }
                    }
                }
            }
            Event::Start(Tag::Heading { .. }) => {
                let heading = &text[range.clone()];
                let lines: Vec<_> = heading.lines().collect();
                if lines.len() > 2 {
                    let last = lines.last().unwrap().trim();
                    if !last.is_empty()
                        && (last.bytes().all(|c| c == b'-') || last.bytes().all(|c| c == b'='))
                    {
                        let mut at = range.start;
                        for line in &lines[..lines.len() - 1] {
                            let end = line.trim_end_matches([' ', '\t']).len();
                            if end < line.len() {
                                edits.push((at + end..at + line.len(), String::new()));
                            }
                            at += line.len() + 1;
                        }
                        let underline = lines.last().unwrap();
                        let indentation = if list_depth > 0 {
                            &underline[..underline.len()
                                - underline.trim_start_matches([' ', '\t']).len()]
                        } else {
                            ""
                        };
                        let width = lines[lines.len() - 2].trim().encode_utf16().count().max(3);
                        edits.push((
                            at..at + underline.len(),
                            format!(
                                "{}{}",
                                indentation,
                                (last.as_bytes()[0] as char).to_string().repeat(width)
                            ),
                        ));
                    }
                } else if let [first, last] = lines.as_slice() {
                    let marker = last.trim();
                    if !marker.is_empty()
                        && (marker.bytes().all(|c| c == b'-') || marker.bytes().all(|c| c == b'='))
                    {
                        let at = range.start + first.len() + 1;
                        let end = first.trim_end_matches([' ', '\t']).len();
                        if end < first.len() {
                            edits.push((
                                range.start + end..range.start + first.len(),
                                String::new(),
                            ));
                        }
                        edits.push((
                            at..at + last.len(),
                            format!(
                                "{}{}",
                                if list_depth > 0 {
                                    &last[..last.len() - last.trim_start_matches([' ', '\t']).len()]
                                } else {
                                    ""
                                },
                                (marker.as_bytes()[0] as char)
                                    .to_string()
                                    .repeat(first.trim().encode_utf16().count().max(3)),
                            ),
                        ));
                    }
                } else if let Some(first) = heading.lines().next() {
                    if first.starts_with('#') && !first.contains('[') {
                        let open = first.bytes().take_while(|c| *c == b'#').count();
                        let tail = first[open..].trim_matches([' ', '\t']);
                        let closing = tail.len() - tail.trim_end_matches('#').len();
                        let body = &tail[..tail.len() - closing];
                        let has_close =
                            closing > 0 && (body.is_empty() || body.ends_with([' ', '\t']));
                        let formatted = if has_close {
                            format!(
                                "{} {} {}",
                                &first[..open],
                                body.trim_end_matches([' ', '\t']),
                                "#".repeat(closing)
                            )
                        } else {
                            format!("{} {}", &first[..open], tail)
                        };
                        if formatted != first {
                            edits.push((range.start..range.start + first.len(), formatted));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    for range in quotes {
        if quoted_items
            .iter()
            .any(|item| range.start <= item.start && item.end <= range.end)
        {
            continue;
        }
        let start = text[..range.start].rfind('\n').map_or(0, |n| n + 1);
        let mut at = start;
        for line in text[start..range.end].split_inclusive('\n') {
            let end = at + line.len();
            if !protected.iter().any(|r| r.start < end && at < r.end) {
                let mut pos = line.len() - line.trim_start_matches([' ', '\t']).len();
                while line.as_bytes().get(pos) == Some(&b'>') {
                    let after = pos + 1;
                    let count = line[after..]
                        .bytes()
                        .take_while(|b| *b == b' ' || *b == b'\t')
                        .count();
                    let remaining = &line[after + count..];
                    if count < 5 {
                        let wanted = if remaining.is_empty() || remaining == "\n" {
                            ""
                        } else {
                            " "
                        };
                        if &line[after..after + count] != wanted {
                            edits.push((at + after..at + after + count, wanted.into()));
                        }
                    }
                    pos = after + count;
                }
            }
            at = end;
        }
    }
    let mut at = 0;
    let mut blank = false;
    for line in text.split_inclusive('\n') {
        let in_protected = protected.iter().any(|r| r.start <= at && at < r.end);
        let in_indented_code = indented_code
            .iter()
            .any(|r| r.start < at + line.len() && at < r.end);
        if in_indented_code && line.trim().is_empty() && line.ends_with('\n') && line != "\n" {
            edits.push((at..at + line.len(), "\n".into()));
            blank = false;
        } else if !in_protected && line.trim().is_empty() {
            if blank {
                edits.push((at..at + line.len(), String::new()));
            } else if line.ends_with('\n') && line != "\n" {
                edits.push((at..at + line.len(), "\n".into()));
            }
            blank = true;
        } else {
            blank = false;
        }
        at += line.len();
    }
    apply_edits(text, edits)
}
fn normalize_quotes(text: &str) -> String {
    let view = commonmark_view(text);
    // Group contiguous quote markers with item widths in lexical container order.
    #[derive(Clone)]
    enum Frame {
        Quote(std::ops::Range<usize>),
        Item(std::ops::Range<usize>, usize),
    }
    let mut frames = Vec::new();
    let mut quote_stack = 0usize;
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(Tag::BlockQuote(_)) => {
                quote_stack += 1;
                frames.push(Frame::Quote(range));
            }
            Event::End(pulldown_cmark::TagEnd::BlockQuote(_)) => {
                quote_stack = quote_stack.saturating_sub(1)
            }
            Event::Start(Tag::Item) if quote_stack > 0 => {
                let tail = &text[range.start..];
                let digits = tail.bytes().take_while(u8::is_ascii_digit).count();
                let width = if digits > 0 { digits + 2 } else { 2 };
                frames.push(Frame::Item(range, width));
            }
            _ => {}
        }
    }
    let mut ranges = Vec::new();
    let mut code = Vec::new();
    let mut headings = Vec::new();
    let mut depth = 0usize;
    let mut list_depth = 0usize;
    let mut outside_list_depth = 0usize;
    for (event, range) in Parser::new(&view).into_offset_iter() {
        match event {
            Event::Start(Tag::List(_)) => list_depth += 1,
            Event::End(pulldown_cmark::TagEnd::List(_)) => {
                list_depth = list_depth.saturating_sub(1)
            }
            Event::Start(Tag::BlockQuote(_)) => {
                depth += 1;
                if depth == 1 && list_depth == 0 {
                    outside_list_depth = depth;
                }
                if outside_list_depth != 0 {
                    ranges.push((range, depth));
                }
            }
            Event::End(pulldown_cmark::TagEnd::BlockQuote(_)) => {
                if depth == 1 {
                    outside_list_depth = 0;
                }
                depth = depth.saturating_sub(1);
            }
            Event::Start(Tag::Heading { .. }) if outside_list_depth != 0 => {
                headings.push((range, depth))
            }
            Event::Start(Tag::CodeBlock(_)) if outside_list_depth != 0 => code.push((range, depth)),
            _ => {}
        }
    }
    if ranges.is_empty() {
        return text.to_owned();
    }
    let roots: Vec<_> = ranges
        .iter()
        .filter(|(_, depth)| *depth == 1)
        .map(|(r, _)| r.clone())
        .collect();
    let mut edits = Vec::new();
    for root in roots {
        let start = text[..root.start].rfind('\n').map_or(0, |n| n + 1);
        if frames
            .iter()
            .any(|f| matches!(f, Frame::Item(r,_) if root.start <= r.start && r.end <= root.end))
        {
            let mut at = start;
            for line in text[start..root.end].split_inclusive('\n') {
                let end = at + line.len();
                let mut prefix = String::new();
                let mut quotes = 0usize;
                for frame in &frames {
                    let r = match frame {
                        Frame::Quote(r) | Frame::Item(r, _) => r,
                    };
                    if r.start >= end || r.end <= at || r.start < root.start || r.end > root.end {
                        continue;
                    }
                    match frame {
                        Frame::Quote(_) => quotes += 1,
                        Frame::Item(_, width) => {
                            if quotes > 0 {
                                prefix.push_str(&">".repeat(quotes));
                                prefix.push(' ');
                                quotes = 0;
                            }
                            if r.start >= at {
                                break;
                            } // Item marker remains on this line.
                            prefix.push_str(&" ".repeat(*width));
                        }
                    }
                }
                if quotes > 0 {
                    prefix.push_str(&">".repeat(quotes));
                    prefix.push(' ');
                }
                let mut pos = line.len() - line.trim_start_matches([' ', '\t']).len();
                while line.as_bytes().get(pos) == Some(&b'>') {
                    pos += 1;
                    while matches!(line.as_bytes().get(pos), Some(b' ' | b'\t')) {
                        pos += 1;
                    }
                }
                let blank = line[pos..].trim().is_empty();
                if blank {
                    prefix = prefix.trim_end().to_owned();
                }
                if text[at..at + pos] != prefix {
                    edits.push((at..at + pos, prefix));
                }
                at = end;
            }
            continue;
        }
        let mut lines = Vec::new();
        let mut at = start;
        for line in text[start..root.end].split_inclusive('\n') {
            let end = at + line.len();
            let nesting = ranges
                .iter()
                .filter(|(r, _)| r.start < end && at < r.end)
                .map(|(_, depth)| *depth)
                .max()
                .unwrap_or(1);
            let mut pos = line.len() - line.trim_start_matches([' ', '\t']).len();
            let mut count = 0;
            let code_line = code.iter().any(|(r, _)| r.start < end && at < r.end);
            while count < nesting && line.as_bytes().get(pos) == Some(&b'>') {
                count += 1;
                pos += 1;
                if code_line {
                    if matches!(line.as_bytes().get(pos), Some(b' ' | b'\t')) {
                        pos += 1;
                    }
                } else {
                    while matches!(line.as_bytes().get(pos), Some(b' ' | b'\t')) {
                        pos += 1;
                    }
                }
            }
            if count == 0 && code_line {
                pos = 0;
            }
            let blank = line[pos..].trim().is_empty();
            lines.push((at, end, pos, nesting, blank));
            at = end;
        }
        let first = lines.iter().position(|line| !line.4);
        let last = lines.iter().rposition(|line| !line.4);
        for (i, (at, end, pos, nesting, blank)) in lines.into_iter().enumerate() {
            if first.is_none() || i < first.unwrap() || i > last.unwrap() {
                let separator = if first.is_some()
                    && i > last.unwrap()
                    && root.end < text.len()
                    && !text[root.end..].starts_with('\n')
                {
                    "\n"
                } else {
                    ""
                };
                edits.push((at..end, separator.into()));
            } else {
                let prefix = format!("{}{}", ">".repeat(nesting), if blank { "" } else { " " });
                if text[at..at + pos] != prefix {
                    edits.push((at..at + pos, prefix));
                }
            }
        }
        for (heading, nesting) in &headings {
            if root.start <= heading.start && heading.start < root.end {
                let line_start = text[..heading.start].rfind('\n').map_or(0, |n| n + 1);
                if line_start > root.start {
                    let previous = text[..line_start]
                        .trim_end_matches('\n')
                        .rsplit('\n')
                        .next()
                        .unwrap_or("");
                    let has_text = !previous.trim_matches(['>', ' ', '\t', '\r']).is_empty();
                    let continuing = ranges
                        .iter()
                        .filter(|(range, _)| range.start < line_start && heading.start < range.end)
                        .count();
                    if has_text && continuing > 0 {
                        edits.push((
                            line_start..line_start,
                            format!("{}\n", ">".repeat(continuing)),
                        ));
                    }
                }
            }
            if root.start <= heading.start && heading.end < root.end {
                let next_end = text[heading.end..root.end]
                    .find('\n')
                    .map_or(root.end, |n| heading.end + n);
                let next = text[heading.end..next_end].trim().trim_matches('>').trim();
                if !next.is_empty() {
                    edits.push((
                        heading.end..heading.end,
                        format!("{}\n", ">".repeat(*nesting)),
                    ));
                }
            }
        }
        for (fence, nesting) in &code {
            if root.start > fence.start || fence.end > root.end {
                continue;
            }
            let block = &text[fence.clone()];
            let Some(first) = block.lines().next() else {
                continue;
            };
            let first = first.trim_start_matches(' ');
            let Some(ch @ ('`' | '~')) = first.chars().next() else {
                continue;
            };
            let length = first.chars().take_while(|c| *c == ch).count();
            if length < 3 {
                continue;
            }
            let closed = block.lines().skip(1).last().is_some_and(|line| {
                let line = line.trim_start_matches([' ', '>']);
                let count = line.chars().take_while(|c| *c == ch).count();
                count >= length && line[count..].trim().is_empty()
            });
            if !closed {
                let marker = ch.to_string().repeat(length);
                let newline = if block.ends_with('\n') { "" } else { "\n" };
                edits.push((
                    fence.end..fence.end,
                    format!("{newline}{} {marker}\n", ">".repeat(*nesting)),
                ));
            }
        }
    }
    apply_edits(text, edits)
}

#[cfg(test)]
mod tests {
    use super::{format, format_with_diagnostics, format_with_references, kotlin_space, selected};
    use crate::template::Graph;
    use serde_json::json;
    use std::collections::BTreeMap;
    #[test]
    fn global_emptiness_differs_from_selected_platform_text() {
        let snapshot = json!({"schema":"gluecodium.reference-model.snapshot","version":1,"root":{"$ref":"c"},"nodes":[{"id":"c","class":"com.here.gluecodium.model.lime.LimeComment","properties":{"isExcluded":false,"placeholders":{}}}]});
        let mut graph = Graph::import(Some(&snapshot), None).unwrap();
        graph
            .attach_raw_comments(&json!({"c":[["Java","other platform"]]}))
            .unwrap();
        assert_eq!(
            graph.property(&json!({"$ref":"c"}), "isEmpty").unwrap(),
            Some(json!(false))
        );
        assert_eq!(
            selected(&graph, &json!({"$ref":"c"})).unwrap(),
            Some(String::new())
        );
    }
    #[test]
    fn expanded_placeholder_size_is_bounded() {
        let mut nodes = Vec::new();
        let mut raw = serde_json::Map::new();
        for index in 0..22 {
            let id = format!("n{index}");
            let placeholders = if index < 21 {
                json!({"next":{"$ref":format!("n{}", index + 1)}})
            } else {
                json!({})
            };
            nodes.push(json!({"id":id,"class":"com.here.gluecodium.model.lime.LimeComment","properties":{"placeholders":placeholders}}));
            raw.insert(
                id,
                if index < 21 {
                    json!([["Placeholder", "next"], ["Placeholder", "next"]])
                } else {
                    json!([["", "a"]])
                },
            );
        }
        let snapshot = json!({"schema":"gluecodium.reference-model.snapshot","version":1,"root":{"$ref":"n0"},"nodes":nodes});
        let mut graph = Graph::import(Some(&snapshot), None).unwrap();
        graph.attach_raw_comments(&raw.into()).unwrap();
        assert!(selected(&graph, &json!({"$ref":"n0"}))
            .unwrap_err()
            .contains("size limit"));
    }
    #[test]
    fn renders_markdown_and_resolves_scoped_links() {
        let names = BTreeMap::from([(
            "smoke.Example.member".into(),
            "::smoke::Example::member".into(),
        )]);
        assert_eq!(
            format_with_references(
                "See [member] and [label][member].",
                "smoke.Example",
                &names,
                true
            )
            .unwrap(),
            "See ::smoke::Example::member and [label]::smoke::Example::member."
        );
        assert_eq!(
            format("**bold**\n\n# Heading\n## Next").unwrap(),
            "**bold**\n\n# Heading\n\n## Next"
        );
        assert!(format_with_references("[unknown]", "smoke", &names, true).is_err());
        assert_eq!(
            format_with_references(
                "[external]\n\n[external]: https://example.com",
                "smoke",
                &names,
                true
            )
            .unwrap(),
            "[external]\n\n[external]: https://example.com"
        );
        assert!(kotlin_space('\u{a0}'));
        assert!(kotlin_space('\u{1c}'));
        assert!(!kotlin_space('\u{85}'));
    }
    #[test]
    fn formats_noncanonical_markdown_like_flexmark() {
        assert_eq!(
            format("-  a\n- b\n   -    nested\n\n1.  first\n7. second").unwrap(),
            "- a\n- b\n  - nested\n\n1. first\n2. second"
        );
        assert_eq!(
            format("#head\n\n# header  ##\nunder\n----").unwrap(),
            "#head\n\n# header ##\n\nunder\n-----"
        );
        assert_eq!(
            format("```cpp  extra\n int n;\n```\n\n    indented").unwrap(),
            "```cpp  extra\nint n;\n```\n\n    indented"
        );
        assert_eq!(
            format("a   \nb\\\nc\n\n\n\nlast").unwrap(),
            "a   \nb\\\nc\n\nlast"
        );
        assert_eq!(
            format(">quote\n>    x\n>\n> third").unwrap(),
            "> quote\n> x\n>\n> third"
        );
        assert_eq!(
            format("[ title ]( https://example.com  \" x \" )").unwrap(),
            "[title](https://example.com \" x \")"
        );
        assert_eq!(format("- - foo").unwrap(), "- - foo");
        assert_eq!(format("1. - 2. foo").unwrap(), "1. - 2. foo");
        assert_eq!(format("Foo\n    ***").unwrap(), "Foo\n***");
        assert_eq!(format("foo\n    # bar").unwrap(), "foo\n# bar");
        assert_eq!(
            format("    ```\n    aaa\n    ```").unwrap(),
            "```\naaa\n```\n```"
        );
        assert_eq!(format("> bar\n>\nbaz").unwrap(), "> bar\n\nbaz");
        assert_eq!(
            format("~~~ aa ``` ~~~\nfoo\n~~~").unwrap(),
            "~~~ aa ``` ~~~\nfoo\n\n~~~\n~~~"
        );
        assert_eq!(format("~~~ a ` b\nfoo\n~~~").unwrap(), "~~~a ` b\nfoo\n~~~");
    }

    #[test]
    fn formats_reference_definitions_and_surrounding_blocks() {
        assert_eq!(
            format("[foo]: /url\n\"title\" ok").unwrap(),
            "[foo]: /url\n\n\"title\" ok"
        );
        assert_eq!(
            format("[Foo\n  bar]: /url\n\n[Baz][Foo bar]").unwrap(),
            "[Foo\nbar]: /url\n\n[Baz][Foo bar]"
        );
        assert_eq!(format("aaa\n  \n\n# aaa").unwrap(), "aaa\n\n# aaa");
        assert_eq!(
            format("<table>\n\n  <tr>\n\n</table>").unwrap(),
            "<table>\n\n  <tr>\n\n</table>"
        );
        assert_eq!(
            format("[foo]: /url1\n\n[foo]: /url2\n\n[bar][foo]").unwrap(),
            "[foo]: /url1\n[foo]: /url2\n\n[bar][foo]"
        );
        assert_eq!(
            format("[\n ]\n\n[\n ]: /uri").unwrap(),
            "[\n ]\n\n[\n ]: /uri"
        );
        assert_eq!(
            format("Foo *bar\nbaz*\t\n====").unwrap(),
            "Foo *bar\nbaz*\n===="
        );
        assert_eq!(format("😀😀\n===").unwrap(), "😀😀\n====");
        assert_eq!(format("𝒜𝓑\n---").unwrap(), "𝒜𝓑\n----");
    }

    #[test]
    fn formats_quoted_setext_headings_with_their_container_prefix() {
        assert_eq!(format("> alpha\n> ---").unwrap(), "> alpha\n  >>>>>");
        assert_eq!(
            format("> - alpha\n>   -----\n> - b").unwrap(),
            "> - \n>\n>   alpha\n>   >>>>>\n>\n> - b"
        );
        assert_eq!(
            format("> alpha\n> ---\n\nsecond\n===").unwrap(),
            "> alpha\n  >>>>>\n\nsecond\n======"
        );
    }

    #[test]
    fn formats_terminal_quoted_atx_headings() {
        assert_eq!(
            format("> # Foo\n    > bar\n    > baz").unwrap(),
            "# Foo\n\n    > bar\n    > baz"
        );
        assert_eq!(format("> Hi\n> # Foo").unwrap(), "> Hi\n>\n  # Foo");
        assert_eq!(
            format("- > # Foo\n\nbar").unwrap(),
            "- > \n  >\n    # Foo\n\nbar"
        );
        assert_eq!(
            format("- > A\n  > # Foo").unwrap(),
            "- > \n  >\n  > A\n  >\n    # Foo"
        );
    }

    #[test]
    fn emits_pending_quoted_reference_and_html_block_prefixes() {
        assert_eq!(format("> [a]: /a").unwrap(), "> [a]: /a\n>");
        assert_eq!(format("> [a]: /a\n> text").unwrap(), "> [a]: /a\n>\n> text");
        assert_eq!(format(">> [a]: /a").unwrap(), ">> [a]: /a\n>>");
        assert_eq!(
            format("> <div>\n> foo\n\nbar").unwrap(),
            "> <div>\n> foo\n>\nbar"
        );
        assert_eq!(format("> <div>\n> foo").unwrap(), "> <div>\n> foo");
    }

    #[test]
    fn quoted_reference_continuations_are_links_until_a_blank_line() {
        let names = BTreeMap::new();
        let text = "> [a]: /a\n> [b]: /b";
        let (rendered, warnings) =
            format_with_diagnostics(text, "review.Api", &names, false).unwrap();
        assert_eq!(rendered, "> [a]: /a\n>\n> [b]: /b");
        assert_eq!(warnings.len(), 1);
        assert_eq!(
            warnings[0].message,
            "Failed to resolve documentation reference [b]"
        );
        assert!(format_with_diagnostics(text, "review.Api", &names, true).is_err());
        let separated = "> [a]: /a\n>\n> [b]: /b";
        let (rendered, warnings) =
            format_with_diagnostics(separated, "review.Api", &names, true).unwrap();
        assert_eq!(rendered, "> [a]: /a\n> [b]: /b\n>");
        assert!(warnings.is_empty());
        assert!(
            format_with_diagnostics("- [a]: /a\n  [b]: /b", "review.Api", &names, true).is_ok()
        );
    }

    #[test]
    fn formats_html_comments_and_indented_code_blocks() {
        assert_eq!(
            format("<!-- X\n   y\n   z -->\nnext").unwrap(),
            "<!-- X\ny\nz -->\nnext"
        );
        assert_eq!(
            format("<!-- hi -->abcdef\nnext").unwrap(),
            "<!-- hi -->abc-->\nnext"
        );
        assert_eq!(
            format("text\n\n<!-- x -->\n\n- item").unwrap(),
            "text\n\n<!-- x -->\n- item"
        );
        assert_eq!(
            format("text\n\n<!-- x -->\n\n# heading").unwrap(),
            "text\n\n<!-- x -->\n\n# heading"
        );
        assert_eq!(
            format("    chunk1\n      \n      chunk2").unwrap(),
            "chunk1\n\n    chunk2"
        );
        assert_eq!(format(">\t\tfoo").unwrap(), "foo");
        assert_eq!(
            format(">     foo\n>       bar").unwrap(),
            ">     foo\n    bar"
        );
        assert_eq!(
            format(">     foo\n>     bar\n\nnext").unwrap(),
            ">     foo\n>     bar\n\nnext"
        );
        assert_eq!(
            format("> -     code\n>       more").unwrap(),
            "> - \n>\n>       code\n    more"
        );
    }

    #[test]
    fn retains_nested_code_and_separates_loose_list_items() {
        assert_eq!(
            format("1.  foo\n\n    ```\n    bar\n    ```\n\n    baz").unwrap(),
            "1. foo\n\n   ```\n   bar\n   ```\n\n   baz"
        );
        assert_eq!(format("- a\n- b\n\n- c").unwrap(), "- a\n\n- b\n\n- c");
        assert_eq!(format("- foo\n-\n- bar").unwrap(), "- foo\n- \n- bar");
        assert_eq!(
            format("  1.  A paragraph\n      with two lines.\n\n          indented code\n\n      > A block quote.").unwrap(),
            "1. A paragraph\n   with two lines.\n\n       indented code\n\n   > A block quote."
        );
        assert_eq!(format(" -    one\n\n      two").unwrap(), "- one\n\n  two");
        assert_eq!(format("-\n  foo").unwrap(), "- foo");
        assert_eq!(format("-   \n  foo").unwrap(), "- foo");
        assert_eq!(
            format("- a\n- ```\n  b\n  ```\n- c").unwrap(),
            "- a\n- \n\n  ```\n  b\n  ```\n- c"
        );
        assert_eq!(
            format("1.      indented code\n\n   paragraph\n\n       more code").unwrap(),
            "1. \n\n       indented code\n\n   paragraph\n\n       more code"
        );
        assert_eq!(
            format("- # Foo\n- Bar\n  ---\n  baz").unwrap(),
            "- \n\n  # Foo\n\n- \n\n  Bar\n  ---\n\n  baz"
        );
        assert_eq!(
            format("- a\n  - b\n\n    c\n- d").unwrap(),
            "- a\n  - b\n\n    c\n\n- d"
        );
        assert_eq!(
            format("- a\n  - b\n  - c\n\n- d\n  - e\n  - f").unwrap(),
            "- a\n\n  - b\n  - c\n- d\n\n  - e\n  - f"
        );
        assert_eq!(
            format("* a\n  > b\n  >\n* c").unwrap(),
            "* a\n\n  > b\n\n* c"
        );
        assert_eq!(
            format("- a\n  > b\n  ```\n  c\n  ```\n- d").unwrap(),
            "- a\n\n  > b\n\n  ```\n  c\n  ```\n- d"
        );
        assert_eq!(
            format("> 1. > Blockquote\ncontinued here.").unwrap(),
            "> 1. > Blockquote\n>    > continued here."
        );
        assert_eq!(
            format("   > > 1.  one\n>>\n>>     two").unwrap(),
            ">> 1. one\n>>\n>>    two"
        );
        assert_eq!(
            format("> - alpha\n>   beta").unwrap(),
            "> - alpha\n>   beta"
        );
        assert_eq!(
            format("> - > alpha\nbeta").unwrap(),
            "> - > alpha\n>   > beta"
        );
        assert_eq!(
            format("> - > alpha\n>   >\n>   > beta").unwrap(),
            "> - > \n>   >\n>   > alpha\n>   >\n>   > beta"
        );
        assert_eq!(
            format("> - ```\n>   code\n>   ```").unwrap(),
            "> - \n>\n>   ```\n>   code\n>   ```"
        );
        assert_eq!(format("> - a\n>\n> - b").unwrap(), "> - a\n>\n> - b");
        assert_eq!(
            format("> - a\n>   # heading\n>   more").unwrap(),
            "> - a\n>\n>   # heading\n>\n>   more"
        );
        assert_eq!(format("> foo\n    - bar").unwrap(), "> foo\n> - bar");
        assert_eq!(format("- foo\n\n\t\tbar").unwrap(), "- foo\n\n      bar");
        assert_eq!(format("- <div>\n- foo").unwrap(), "- \n\n  <div>\n\n- foo");
    }

    #[test]
    fn formats_evolving_list_indentation_without_changing_code_or_html() {
        assert_eq!(
            format("- a\n - b\n  - c\n   - d\n    - e").unwrap(),
            "- a\n- b\n- c\n- d\n- e"
        );
        assert_eq!(
            format("1. a\n\n  2. b\n\n    3. c").unwrap(),
            "1. a\n\n2. b\n\n3. c"
        );
        assert_eq!(
            format("- a\n - b\n  - c\n   - d\n   ```\n    - code\n   ```").unwrap(),
            "- a\n- b\n- c\n- d\n\n```\n- code\n```"
        );
        assert_eq!(
            format("- a\n - b\n  - c\n   - d\n   <div>\n    - html\n   </div>").unwrap(),
            "- a\n- b\n- c\n- d\n\n   <div>\n    - html\n   </div>"
        );
    }
    #[test]
    fn unresolved_references_are_returned_as_warnings_or_errors() {
        let names = BTreeMap::new();
        let (rendered, warnings) = format_with_diagnostics(
            "[first] and [second], with [external].\n\n[external]: https://example.com",
            "smoke.Example",
            &names,
            false,
        )
        .unwrap();
        assert!(rendered.contains("[first] and [second]"));
        assert!(warnings.iter().all(|w| w.scope == "smoke.Example"));
        assert_eq!(
            warnings
                .iter()
                .map(|w| w.message.as_str())
                .collect::<Vec<_>>(),
            [
                "Failed to resolve documentation reference [first]",
                "Failed to resolve documentation reference [second]"
            ]
        );
        assert_eq!(
            format_with_diagnostics("[first]", "smoke.Example", &names, true).unwrap_err(),
            warnings[0].message
        );
    }

    #[test]
    fn setext_headings_do_not_define_documentation_references() {
        let names = BTreeMap::from([("review.Foo".into(), "::review::Foo".into())]);
        let text = "[Foo]: /url\n===\n[Foo]";
        assert_eq!(
            format_with_references(text, "review.Api", &names, true).unwrap(),
            "::review::Foo: /url\n===================\n\n::review::Foo"
        );
        let (_, warnings) =
            format_with_diagnostics(text, "review.Api", &BTreeMap::new(), false).unwrap();
        assert_eq!(warnings.len(), 2);
        assert!(format_with_diagnostics(text, "review.Api", &BTreeMap::new(), true).is_err());
        let (multiline, warnings) = format_with_diagnostics(
            "[Foo]: /url\nmore\n===\n[Foo]",
            "review.Api",
            &BTreeMap::new(),
            false,
        )
        .unwrap();
        assert_eq!(multiline, "[Foo]: /url\nmore\n====\n\n[Foo]");
        assert_eq!(warnings.len(), 2);
        for nested in [
            "> [Foo]: /url\n> ===\n> [Foo]",
            "- [Foo]: /url\n  ===\n  [Foo]",
            "> - [Foo]: /url\n>   ===\n>   [Foo]",
        ] {
            let (_, warnings) =
                format_with_diagnostics(nested, "review.Api", &BTreeMap::new(), false).unwrap();
            assert_eq!(warnings.len(), 2, "{nested:?}");
            assert!(format_with_diagnostics(nested, "review.Api", &BTreeMap::new(), true).is_err());
        }
        assert_eq!(
            format_with_diagnostics(
                "> [Foo]: /url\n> ===\n> [Foo]",
                "review.Api",
                &BTreeMap::new(),
                false
            )
            .unwrap()
            .0,
            "> [Foo]: /url\n> >>>>>>>>>>>\n>\n> [Foo]"
        );
        assert_eq!(
            format_with_references("[Foo]: /url\n\n===\n[Foo]", "review.Api", &names, true)
                .unwrap(),
            "[Foo]: /url\n\n===\n[Foo]"
        );
    }
}
