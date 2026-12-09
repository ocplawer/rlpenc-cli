use rlpenc::{encode, presets, to_hex};

#[test]
fn preset_table_covers_common_vectors() {
    let table = presets();
    assert_eq!(table.len(), 5);
    assert_eq!(to_hex(&encode(&table["empty"])), "0x80");
    assert_eq!(to_hex(&encode(&table["true"])), "0x01");
    assert_eq!(to_hex(&encode(&table["cat"])), "0x83636174");
    assert_eq!(to_hex(&encode(&table["dog"])), "0x83646f67");
    assert_eq!(to_hex(&encode(&table["pair"])), "0xc88363617483646f67");
}

#[test]
fn preset_names_sort_for_display() {
    let mut names: Vec<&str> = presets().keys().copied().collect();
    names.sort_unstable();
    assert_eq!(names, vec!["cat", "dog", "empty", "pair", "true"]);
}
