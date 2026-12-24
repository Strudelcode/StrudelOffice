//! Hilfsprogramm für Prüfungen außerhalb von cargo test:
//! Importiert alle gültigen Dateien aus testdata/, exportiert sie als
//! .docx/.xlsx/.pptx in einen Zielordner und gibt den Rundlauf-Bericht aus.
//!
//! Aufruf: cargo run -p strudel-core --example export_testdata -- /tmp/out

use std::time::Instant;

fn main() {
    let out_dir = std::env::args().nth(1).unwrap_or_else(|| "export-out".to_string());
    std::fs::create_dir_all(&out_dir).expect("Zielordner");
    let base = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/");
    let files = [
        "import-basis.docx",
        "typisch-20-seiten.docx",
        "import-basis.xlsx",
        "typisch-5000-zellen.xlsx",
        "import-basis.pptx",
        "typisch-20-folien.pptx",
    ];
    let mut total_deviations = 0usize;
    for file in files {
        let data = std::fs::read(format!("{base}{file}")).expect("Testdatei");
        let t0 = Instant::now();
        let imported = strudel_core::import_office(&data, file).expect("Import");
        let t_import = t0.elapsed();
        let t1 = Instant::now();
        let (ext, bytes) = match &imported {
            strudel_core::Imported::Writer(doc) => ("docx", strudel_core::docx::export_docx(doc)),
            strudel_core::Imported::Calc(wb) => ("xlsx", strudel_core::xlsx::export_xlsx(wb)),
            strudel_core::Imported::Slides(pres) => ("pptx", strudel_core::pptx::export_pptx(pres)),
        };
        let t_export = t1.elapsed();
        let name = format!("{}.{}", file.rsplit_once('.').map(|(s, _)| s).unwrap_or(file), ext);
        std::fs::write(format!("{out_dir}/{name}"), &bytes).expect("schreiben");
        let t2 = Instant::now();
        let rep = strudel_core::roundtrip::roundtrip(file, &data).expect("Rundlauf");
        let t_round = t2.elapsed();
        total_deviations += rep.deviations.len();
        println!(
            "{file} -> {name}: {} B, Import {:.1} ms, Export {:.1} ms, Rundlauf gesamt {:.1} ms, Abweichungen: {}",
            bytes.len(),
            t_import.as_secs_f64() * 1000.0,
            t_export.as_secs_f64() * 1000.0,
            t_round.as_secs_f64() * 1000.0,
            rep.deviations.len()
        );
        for dev in &rep.deviations {
            println!("    - {dev}");
        }
    }
    println!("AUSGABE {out_dir} — Abweichungen insgesamt: {total_deviations}");
}
