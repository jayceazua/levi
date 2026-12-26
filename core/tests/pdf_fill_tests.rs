//! Integration tests for `core/src/pdf_fill.rs` `AcroForm` PDF filling.

use std::collections::BTreeMap;

use levi_core::pdf_fill::fill_acroform_pdf;
use lopdf::{Dictionary, Document, Object, StringFormat, dictionary};
use tempfile::tempdir;

fn build_blank_acroform_pdf(path: &std::path::Path) {
    let mut document = Document::with_version("1.5");
    let pages_tree_id = document.new_object_id();
    let street_field_id = document.add_object(dictionary! {
        "Type" => "Annot",
        "Subtype" => "Widget",
        "FT" => "Tx",
        "T" => Object::String(b"f1_04[0]".to_vec(), StringFormat::Literal),
        "V" => Object::String(b"".to_vec(), StringFormat::Literal),
    });
    let wages_field_id = document.add_object(dictionary! {
        "Type" => "Annot",
        "Subtype" => "Widget",
        "FT" => "Tx",
        "T" => Object::String(b"f1_25[0]".to_vec(), StringFormat::Literal),
        "V" => Object::String(b"".to_vec(), StringFormat::Literal),
    });
    let page_id = document.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_tree_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Annots" => vec![street_field_id.into(), wages_field_id.into()],
    });
    let pages = Dictionary::from_iter(vec![
        ("Type", "Pages".into()),
        ("Kids", vec![page_id.into()].into()),
        ("Count", 1.into()),
    ]);
    document
        .objects
        .insert(pages_tree_id, Object::Dictionary(pages));
    let acroform_id = document.add_object(dictionary! {
        "Fields" => vec![street_field_id.into(), wages_field_id.into()],
    });
    let catalog_id = document.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_tree_id,
        "AcroForm" => acroform_id,
    });
    document.trailer.set("Root", catalog_id);
    document.save(path).expect("save blank template");
}

#[test]
fn fills_matching_acroform_fields_and_reports_unmatched() {
    let temp_directory = tempdir().expect("tempdir");
    let template_path = temp_directory.path().join("f1040_blank.pdf");
    let output_path = temp_directory.path().join("Form_1040_PREFILLED.pdf");
    build_blank_acroform_pdf(&template_path);

    let fields = BTreeMap::from([
        ("f1_04[0]".to_owned(), "742 Evergreen Terrace".to_owned()),
        ("f1_25[0]".to_owned(), "95000.00".to_owned()),
        ("nonexistent[0]".to_owned(), "ignored".to_owned()),
    ]);

    let summary = fill_acroform_pdf(&template_path, &output_path, &fields).expect("fill pdf");
    assert_eq!(summary.fields_filled, 2);
    assert_eq!(summary.unmatched_fields, vec!["nonexistent[0]"]);

    let reloaded = Document::load(&output_path).expect("reload filled pdf");
    let acroform_id = reloaded
        .catalog()
        .expect("catalog")
        .get(b"AcroForm")
        .expect("acroform")
        .as_reference()
        .expect("acroform ref");
    let need_appearances = reloaded
        .get_dictionary(acroform_id)
        .expect("acroform dict")
        .get(b"NeedAppearances")
        .expect("NeedAppearances flag")
        .as_bool()
        .expect("bool");
    assert!(need_appearances);
}
