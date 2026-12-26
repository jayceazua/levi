//! Local `AcroForm` PDF filler using `lopdf` so Levi writes real pre-filled IRS PDFs
//! directly from user-supplied official blank templates (e.g., `f1040.pdf`, `f1040sc.pdf`).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use lopdf::{Dictionary, Document, Object, ObjectId, StringFormat};
use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};

/// Summary returned after filling a local IRS `AcroForm` PDF template.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdfFillSummary {
    /// Absolute or relative output path written on disk.
    pub output_path: String,
    /// Number of `AcroForm` fields populated in the PDF.
    pub fields_filled: usize,
    /// Field names supplied by the caller that were absent from the template PDF.
    pub unmatched_fields: Vec<String>,
}

fn map_pdf_error(path: &Path, message: &str) -> LeviError {
    LeviError::Io {
        path: path.to_path_buf(),
        source: std::io::Error::other(message.to_owned()),
    }
}

fn decode_pdf_field_name(dictionary: &Dictionary) -> Option<String> {
    let name_object = dictionary.get(b"T").ok()?;
    match name_object {
        Object::String(bytes, _) => Some(String::from_utf8_lossy(bytes).into_owned()),
        _ => None,
    }
}

fn collect_field_ids(
    document: &Document,
    object_id: ObjectId,
    prefix: &str,
    out: &mut BTreeMap<String, Vec<ObjectId>>,
) {
    let Ok(dictionary) = document.get_dictionary(object_id) else {
        return;
    };
    let current_name = match decode_pdf_field_name(dictionary) {
        Some(segment) if prefix.is_empty() => segment,
        Some(segment) => format!("{prefix}.{segment}"),
        None => prefix.to_owned(),
    };

    if let Ok(kids) = dictionary.get(b"Kids").and_then(Object::as_array) {
        for kid in kids {
            if let Ok(kid_id) = kid.as_reference() {
                collect_field_ids(document, kid_id, &current_name, out);
            }
        }
        return;
    }

    if !current_name.is_empty() {
        out.entry(current_name).or_default().push(object_id);
    }
}

fn set_need_appearances(document: &mut Document) -> Result<()> {
    let catalog_id = document
        .catalog()
        .map_err(|error| map_pdf_error(Path::new("template.pdf"), &error.to_string()))?
        .get(b"AcroForm")
        .ok()
        .and_then(|object| object.as_reference().ok());

    if let Some(acroform_id) = catalog_id
        && let Ok(acroform_dict) = document.get_dictionary_mut(acroform_id)
    {
        acroform_dict.set(b"NeedAppearances", Object::Boolean(true));
        return Ok(());
    }

    if let Ok(catalog) = document.catalog_mut()
        && let Ok(Object::Dictionary(acroform_dict)) = catalog.get_mut(b"AcroForm")
    {
        acroform_dict.set(b"NeedAppearances", Object::Boolean(true));
    }
    Ok(())
}

/// Fills an official blank IRS `AcroForm` PDF template and writes the result to `output_path`.
///
/// Matches field keys by either full hierarchical name (e.g., `topmostSubform[0].Page1[0].f1_04[0]`)
/// or short leaf name (e.g., `f1_04[0]`). Sets `/NeedAppearances true` so PDF viewers render
/// every populated value cleanly without stripping IRS layout or instructions.
///
/// # Errors
///
/// Returns [`LeviError::Io`] if the template cannot be read, parsed, or saved.
pub fn fill_acroform_pdf(
    template_path: &Path,
    output_path: &Path,
    field_values: &BTreeMap<String, String>,
) -> Result<PdfFillSummary> {
    let mut document = Document::load(template_path)
        .map_err(|error| map_pdf_error(template_path, &error.to_string()))?;

    let root_field_ids: Vec<ObjectId> = document
        .catalog()
        .ok()
        .and_then(|catalog| match catalog.get(b"AcroForm").ok()? {
            Object::Reference(acro_ref) => document.get_dictionary(*acro_ref).ok(),
            Object::Dictionary(acro_dict) => Some(acro_dict),
            _ => None,
        })
        .and_then(|acro_dict| acro_dict.get(b"Fields").ok())
        .and_then(|fields| fields.as_array().ok())
        .map_or_default(|array| {
            array
                .iter()
                .filter_map(|item| item.as_reference().ok())
                .collect()
        });

    let mut full_name_map: BTreeMap<String, Vec<ObjectId>> = BTreeMap::new();
    for field_id in root_field_ids {
        collect_field_ids(&document, field_id, "", &mut full_name_map);
    }

    let mut short_name_map: BTreeMap<String, Vec<ObjectId>> = BTreeMap::new();
    for (full_name, ids) in &full_name_map {
        if let Some(leaf) = full_name.rsplit('.').next() {
            short_name_map
                .entry(leaf.to_owned())
                .or_default()
                .extend(ids.iter().copied());
        }
    }

    let mut fields_filled = 0_usize;
    let mut unmatched_fields = Vec::new();
    for (requested_name, value) in field_values {
        let targets = full_name_map
            .get(requested_name)
            .or_else(|| short_name_map.get(requested_name));
        let Some(target_ids) = targets else {
            unmatched_fields.push(requested_name.clone());
            continue;
        };
        for target_id in target_ids {
            if let Ok(dictionary) = document.get_dictionary_mut(*target_id) {
                dictionary.set(
                    b"V",
                    Object::String(value.as_bytes().to_vec(), StringFormat::Literal),
                );
                // Remove stale cached appearance stream so viewers regenerate from /V.
                dictionary.remove(b"AP");
                fields_filled += 1;
            }
        }
    }

    set_need_appearances(&mut document)?;
    if let Some(parent_directory) = output_path.parent() {
        fs::create_dir_all(parent_directory).map_err(|source| LeviError::Io {
            path: parent_directory.to_path_buf(),
            source,
        })?;
    }
    document
        .save(output_path)
        .map_err(|error| map_pdf_error(output_path, &error.to_string()))?;

    Ok(PdfFillSummary {
        output_path: output_path.display().to_string(),
        fields_filled,
        unmatched_fields,
    })
}
