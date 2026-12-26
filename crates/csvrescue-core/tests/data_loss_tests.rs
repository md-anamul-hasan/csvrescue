//! Nothing may be lost without telling the user: every export and re-parse path is checked here.

use csvrescue_core::core::{CsvDocument, CsvSettings};
use csvrescue_core::encoding::OutputEncoding;
use csvrescue_core::export::{preview_export, preview_xlsx, save_xlsx, to_csv, ExportOptions};

fn open(text: &str) -> CsvDocument {
    CsvDocument::from_bytes(
        "t.csv",
        text.as_bytes(),
        CsvSettings::default(),
        false,
        None,
    )
    .unwrap()
}

#[test]
fn preview_counts_lost_characters_beyond_the_shown_rows() {
    let mut text = String::from("id,name\n");
    for i in 0..60 {
        text += &format!("{i},plain\n");
    }
    text += "60,ঢাকা\n";
    let options = ExportOptions {
        encoding: OutputEncoding::Windows1252,
        ..Default::default()
    };

    let dry_run = preview_export(&open(&text), &options, 18);

    assert_eq!(dry_run.summary.lossy_chars, 4);
    assert!(dry_run.warnings.iter().any(|w| w.contains("4 character")));
}

#[test]
fn an_edit_follows_its_row_when_empty_lines_are_kept() {
    let mut doc = open("id,city\n\n1,Dhaka\n2,Khulna\n");
    let row = doc.rows().iter().position(|r| r[0] == "2").unwrap();
    doc.set_manual_cell_edit(row, 1, "Sylhet".into());

    let settings = CsvSettings {
        skip_empty_lines: !doc.settings.skip_empty_lines,
        ..doc.settings.clone()
    };
    doc.update_settings(settings).unwrap();

    let city = |id: &str| doc.rows().iter().find(|r| r[0] == id).unwrap()[1].clone();
    assert_eq!(city("1"), "Dhaka");
    assert_eq!(city("2"), "Sylhet");
}

#[test]
fn an_edit_never_lands_in_another_cell_when_the_delimiter_changes() {
    let mut doc = open("a,b;c\n1,2;3\n4,5;6\n");
    doc.update_settings(CsvSettings {
        delimiter: Some(','),
        ..doc.settings.clone()
    })
    .unwrap();
    doc.set_manual_cell_edit(1, 1, "fixed".into());

    doc.update_settings(CsvSettings {
        delimiter: Some(';'),
        ..doc.settings.clone()
    })
    .unwrap();

    assert_eq!(doc.rows()[1], ["1,2", "3"]);
}

#[test]
fn formulas_in_the_header_are_neutralised_too() {
    let doc = open("=cmd|' /C calc'!A0,b\n1,2\n");
    let options = ExportOptions {
        sanitize_formulas: true,
        ..Default::default()
    };

    let (csv, summary) = to_csv(doc.rows(), &doc.columns, &options);

    assert!(csv.starts_with("'=cmd"), "{csv}");
    assert_eq!(summary.formulas_sanitized, 1);
}

#[test]
fn cut_cells_and_dropped_characters_are_reported_before_and_after_an_excel_export() {
    let long = "x".repeat(40_000);
    // 20,000 characters, but 40,000 units as Excel counts them
    let emoji = "\u{1F600}".repeat(20_000);
    let doc = open(&format!(
        "id,note\n1,{long}\n2,{emoji}\n3,bell\u{7}\n4,fine\n"
    ));

    let dry_run = preview_xlsx(&doc, &ExportOptions::default(), 18);
    assert_eq!(dry_run.summary.truncated_cells, 2);
    assert_eq!(dry_run.summary.lossy_chars, 1);
    assert_eq!(dry_run.warnings.len(), 2);

    let dir = std::env::temp_dir().join(format!("csvrescue-loss-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let saved = save_xlsx(
        &dir.join("out.xlsx"),
        None,
        doc.rows(),
        &doc.columns,
        true,
        false,
        None,
        None,
    )
    .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(saved.truncated_cells, 2);
    assert_eq!(saved.lossy_chars, 1);
}

#[test]
fn a_clean_file_gives_no_loss_warnings() {
    let doc = open("id,name\n1,Dhaka\n");
    assert!(preview_xlsx(&doc, &ExportOptions::default(), 18)
        .warnings
        .is_empty());
}

#[test]
fn edits_that_cannot_be_placed_are_counted() {
    let mut doc = open("a,b;c\n1,2;3\n");
    doc.set_manual_cell_edit(1, 0, "fixed".into());
    let other = if doc.delimiter == ',' { ';' } else { ',' };
    doc.update_settings(CsvSettings {
        delimiter: Some(other),
        ..doc.settings.clone()
    })
    .unwrap();

    assert_eq!(doc.dropped_edits, 1);
    assert_eq!(doc.summary_dto().dropped_edits, 1);
    assert_eq!(doc.recovery.manual_edits_count, 0);
}

#[test]
fn an_edit_that_widened_its_row_survives_a_settings_change() {
    let mut doc = open("a,b\n1\n");
    doc.set_manual_cell_edit(1, 1, "2".into());
    doc.update_settings(CsvSettings {
        has_header: !doc.settings.has_header,
        ..doc.settings.clone()
    })
    .unwrap();

    assert_eq!(doc.rows()[1], ["1", "2"]);
    assert_eq!(doc.dropped_edits, 0);
}
