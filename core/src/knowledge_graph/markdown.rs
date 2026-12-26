//! Markdown frontmatter and `[[wikilink]]` parsing/rendering for `_levi/knowledge/`.

use std::collections::BTreeMap;

use crate::error::{LeviError, Result};

use super::{KnowledgeLink, KnowledgeNode, KnowledgeNodeKind};

/// Converts a display name or node ID into a safe filesystem filename slug.
#[must_use]
pub fn slugify(raw: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for character in raw.chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        "node".to_owned()
    } else {
        slug
    }
}

/// Extracts `[[target]]` or `[[target|relation]]` wikilinks from Markdown text.
#[must_use]
pub fn extract_wikilinks(body: &str) -> Vec<KnowledgeLink> {
    let mut links = Vec::new();
    let mut rest = body;
    while let Some(start) = rest.find("[[") {
        let after_open = &rest[start + 2..];
        let Some(end) = after_open.find("]]") else {
            break;
        };
        let inner = after_open[..end].trim();
        if !inner.is_empty() {
            let (target, relation) = match inner.split_once('|') {
                Some((t, r)) => (t.trim(), r.trim()),
                None => (inner, "references"),
            };
            if !target.is_empty() {
                links.push(KnowledgeLink {
                    target_id: target.to_owned(),
                    relation: if relation.is_empty() {
                        "references".to_owned()
                    } else {
                        relation.to_owned()
                    },
                });
            }
        }
        rest = &after_open[end + 2..];
    }
    links
}

/// Renders a [`KnowledgeNode`] to canonical Markdown with YAML-style frontmatter.
#[must_use]
pub fn render_node_markdown(node: &KnowledgeNode) -> String {
    let mut lines = vec![
        "---".to_owned(),
        format!("id: {}", node.id),
        format!("kind: {}", node.kind.as_str()),
        format!("title: {}", node.title),
        format!("timeless: {}", node.timeless),
    ];
    if let Some(year) = node.tax_year {
        lines.push(format!("tax_year: {year}"));
    }
    if let Some(cat) = &node.category {
        lines.push(format!("category: {cat}"));
    }
    if let Some(src) = &node.source_ref {
        lines.push(format!("source_ref: {src}"));
    }
    lines.push("---".to_owned());
    lines.push(String::new());
    lines.push(format!("# {}", node.title));
    lines.push(String::new());
    let trimmed_body = node.body.trim();
    if !trimmed_body.is_empty() {
        lines.push(trimmed_body.to_owned());
        lines.push(String::new());
    }
    lines.join("\n")
}

/// Parses a single Markdown file with YAML-style frontmatter into a [`KnowledgeNode`].
///
/// # Errors
///
/// Returns [`LeviError::KnowledgeGraph`] if frontmatter or required keys are invalid.
pub fn parse_node_markdown(content: &str, relative_path: &str) -> Result<KnowledgeNode> {
    let normalized = content.replace("\r\n", "\n");
    let Some(after_start) = normalized.strip_prefix("---\n") else {
        return Err(LeviError::KnowledgeGraph(format!(
            "'{relative_path}' is missing opening frontmatter '---'"
        )));
    };
    let Some((frontmatter, body)) = after_start
        .split_once("\n---\n")
        .or_else(|| after_start.strip_suffix("\n---").map(|fm| (fm, "")))
    else {
        return Err(LeviError::KnowledgeGraph(format!(
            "'{relative_path}' is missing closing frontmatter '---'"
        )));
    };

    let mut fields = BTreeMap::new();
    for raw in frontmatter.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once(':') else {
            return Err(LeviError::KnowledgeGraph(format!(
                "invalid frontmatter line '{line}' in '{relative_path}'"
            )));
        };
        fields.insert(k.trim().to_ascii_lowercase(), v.trim().to_owned());
    }

    let id = require_field(&fields, "id", relative_path)?;
    let kind_raw = require_field(&fields, "kind", relative_path)?;
    let kind = KnowledgeNodeKind::parse(&kind_raw)?;
    let title = require_field(&fields, "title", relative_path)?;
    let timeless = match fields.get("timeless").map(String::as_str) {
        Some("true") => true,
        Some("false") | None => kind != KnowledgeNodeKind::YearRule,
        Some(other) => {
            return Err(LeviError::KnowledgeGraph(format!(
                "invalid boolean '{other}' for 'timeless' in '{relative_path}'"
            )));
        }
    };
    let tax_year = match fields.get("tax_year") {
        Some(raw) if !raw.is_empty() => Some(raw.parse::<i32>().map_err(|error| {
            LeviError::KnowledgeGraph(format!(
                "invalid tax_year '{raw}' in '{relative_path}': {error}"
            ))
        })?),
        _ => None,
    };

    let clean_body = body.trim().to_owned();
    let links = extract_wikilinks(&clean_body);

    Ok(KnowledgeNode {
        id,
        kind,
        title,
        tax_year,
        timeless,
        category: optional_field(&fields, "category"),
        source_ref: optional_field(&fields, "source_ref"),
        body: clean_body,
        relative_path: relative_path.to_owned(),
        links,
    })
}

fn require_field(fields: &BTreeMap<String, String>, key: &str, path: &str) -> Result<String> {
    optional_field(fields, key)
        .ok_or_else(|| LeviError::KnowledgeGraph(format!("'{path}' missing required '{key}'")))
}

fn optional_field(fields: &BTreeMap<String, String>, key: &str) -> Option<String> {
    fields.get(key).filter(|value| !value.is_empty()).cloned()
}
