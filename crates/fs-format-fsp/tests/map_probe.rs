//! A probe of the map module's sheet (fs-module-map `commands.toml` at f4539fc8, fetched raw by sha): the sheet is read as it
//! is, and a refusal fails this row with the fault and the place in the message, so the CI log shows them.

use fs_format_fsp::parse_module;

const MAP: &str = include_str!("sheets/map-f4539fc8.toml");

#[test]
fn the_map_sheet_reads_or_names_its_fault_and_place() {
    match parse_module(MAP) {
        Ok(sheet) => println!("MAP-SHEET OK: {} kinds", sheet.kinds.len()),
        Err(error) => panic!(
            "MAP-SHEET REFUSED: fault {:?} place {:?} text {error}",
            error.fault(),
            error.place()
        ),
    }
}
