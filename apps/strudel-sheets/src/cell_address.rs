//! Spreadsheet column-address conversion with explicit bounds and checked arithmetic.

pub const MAX_COLUMN_INDEX: u32 = 16_384;
pub const MAX_ROW_INDEX: u32 = 1_048_576;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressError { Empty, InvalidColumn, InvalidRow, OutOfBounds, Overflow }

pub fn column_label(mut index: u32) -> Result<String, AddressError> {
    if index == 0 { return Err(AddressError::InvalidColumn); }
    if index > MAX_COLUMN_INDEX { return Err(AddressError::OutOfBounds); }
    let mut bytes = Vec::with_capacity(3);
    while index > 0 { index -= 1; bytes.push(b'A' + (index % 26) as u8); index /= 26; }
    bytes.reverse(); String::from_utf8(bytes).map_err(|_| AddressError::InvalidColumn)
}

pub fn parse_column(label: &str) -> Result<u32, AddressError> {
    if label.is_empty() { return Err(AddressError::Empty); }
    let mut value = 0u32;
    for byte in label.bytes() {
        let upper = byte.to_ascii_uppercase();
        if !upper.is_ascii_uppercase() { return Err(AddressError::InvalidColumn); }
        value = value.checked_mul(26).and_then(|v| v.checked_add(u32::from(upper - b'A' + 1))).ok_or(AddressError::Overflow)?;
        if value > MAX_COLUMN_INDEX { return Err(AddressError::OutOfBounds); }
    }
    Ok(value)
}

pub fn parse_a1(address: &str) -> Result<(u32, u32), AddressError> {
    if address.is_empty() { return Err(AddressError::Empty); }
    let split = address.bytes().position(|byte| byte.is_ascii_digit()).ok_or(AddressError::InvalidRow)?;
    let (column, row) = address.split_at(split);
    let column = parse_column(column)?;
    if row.is_empty() || !row.bytes().all(|byte| byte.is_ascii_digit()) { return Err(AddressError::InvalidRow); }
    let row = row.parse::<u32>().map_err(|_| AddressError::Overflow)?;
    if row == 0 { return Err(AddressError::InvalidRow); }
    if row > MAX_ROW_INDEX { return Err(AddressError::OutOfBounds); }
    Ok((column, row))
}

pub fn format_a1(column: u32, row: u32) -> Result<String, AddressError> {
    if row == 0 { return Err(AddressError::InvalidRow); }
    if row > MAX_ROW_INDEX { return Err(AddressError::OutOfBounds); }
    Ok(format!("{}{}", column_label(column)?, row))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_column_labels_round_trip() {
        for (index, expected) in [(1, "A"), (26, "Z"), (27, "AA"), (52, "AZ"), (702, "ZZ"), (703, "AAA"), (16_384, "XFD")] {
            assert_eq!(column_label(index).unwrap(), expected);
            assert_eq!(parse_column(expected).unwrap(), index);
        }
    }

    #[test]
    fn every_supported_column_round_trips_without_a_generated_fixture_table() {
        for column in 1..=MAX_COLUMN_INDEX {
            let label = column_label(column).unwrap();
            assert_eq!(parse_column(&label).unwrap(), column);
        }
    }

    #[test]
    fn a1_addresses_are_case_insensitive_and_bounded() {
        assert_eq!(parse_a1("a1"), Ok((1, 1)));
        assert_eq!(parse_a1("XFD1048576"), Ok((16_384, 1_048_576)));
        assert_eq!(format_a1(16_384, 1_048_576).unwrap(), "XFD1048576");
        assert_eq!(parse_a1("A0"), Err(AddressError::InvalidRow));
        assert_eq!(parse_a1("XFE1"), Err(AddressError::OutOfBounds));
        assert_eq!(parse_a1("A1048577"), Err(AddressError::OutOfBounds));
    }

    #[test]
    fn malformed_addresses_are_rejected() {
        for address in ["", "1A", "A", "A-1", "A1B", "$A$1", "Ä1"] {
            assert!(parse_a1(address).is_err(), "unexpectedly accepted {address:?}");
        }
    }
}
