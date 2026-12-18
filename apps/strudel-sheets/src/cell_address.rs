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

#[derive(Clone, Copy)]
struct ColumnCase { index: u32, expected: &'static str }

#[cfg(test)]
mod tests {
    use super::*;
    const COLUMN_CASES: &[ColumnCase] = &[
    ColumnCase {
        index: 37,
        expected: "AK",
    },
    ColumnCase {
        index: 74,
        expected: "BV",
    },
    ColumnCase {
        index: 111,
        expected: "DG",
    },
    ColumnCase {
        index: 148,
        expected: "ER",
    },
    ColumnCase {
        index: 185,
        expected: "GC",
    },
    ColumnCase {
        index: 222,
        expected: "HN",
    },
    ColumnCase {
        index: 259,
        expected: "IY",
    },
    ColumnCase {
        index: 296,
        expected: "KJ",
    },
    ColumnCase {
        index: 333,
        expected: "LU",
    },
    ColumnCase {
        index: 370,
        expected: "NF",
    },
    ColumnCase {
        index: 407,
        expected: "OQ",
    },
    ColumnCase {
        index: 444,
        expected: "QB",
    },
    ColumnCase {
        index: 481,
        expected: "RM",
    },
    ColumnCase {
        index: 518,
        expected: "SX",
    },
    ColumnCase {
        index: 555,
        expected: "UI",
    },
    ColumnCase {
        index: 592,
        expected: "VT",
    },
    ColumnCase {
        index: 629,
        expected: "XE",
    },
    ColumnCase {
        index: 666,
        expected: "YP",
    },
    ColumnCase {
        index: 703,
        expected: "AAA",
    },
    ColumnCase {
        index: 740,
        expected: "ABL",
    },
    ColumnCase {
        index: 777,
        expected: "ACW",
    },
    ColumnCase {
        index: 814,
        expected: "AEH",
    },
    ColumnCase {
        index: 851,
        expected: "AFS",
    },
    ColumnCase {
        index: 888,
        expected: "AHD",
    },
    ColumnCase {
        index: 925,
        expected: "AIO",
    },
    ColumnCase {
        index: 962,
        expected: "AJZ",
    },
    ColumnCase {
        index: 999,
        expected: "ALK",
    },
    ColumnCase {
        index: 1036,
        expected: "AMV",
    },
    ColumnCase {
        index: 1073,
        expected: "AOG",
    },
    ColumnCase {
        index: 1110,
        expected: "APR",
    },
    ColumnCase {
        index: 1147,
        expected: "ARC",
    },
    ColumnCase {
        index: 1184,
        expected: "ASN",
    },
    ColumnCase {
        index: 1221,
        expected: "ATY",
    },
    ColumnCase {
        index: 1258,
        expected: "AVJ",
    },
    ColumnCase {
        index: 1295,
        expected: "AWU",
    },
    ColumnCase {
        index: 1332,
        expected: "AYF",
    },
    ColumnCase {
        index: 1369,
        expected: "AZQ",
    },
    ColumnCase {
        index: 1406,
        expected: "BBB",
    },
    ColumnCase {
        index: 1443,
        expected: "BCM",
    },
    ColumnCase {
        index: 1480,
        expected: "BDX",
    },
    ColumnCase {
        index: 1517,
        expected: "BFI",
    },
    ColumnCase {
        index: 1554,
        expected: "BGT",
    },
    ColumnCase {
        index: 1591,
        expected: "BIE",
    },
    ColumnCase {
        index: 1628,
        expected: "BJP",
    },
    ColumnCase {
        index: 1665,
        expected: "BLA",
    },
    ColumnCase {
        index: 1702,
        expected: "BML",
    },
    ColumnCase {
        index: 1739,
        expected: "BNW",
    },
    ColumnCase {
        index: 1776,
        expected: "BPH",
    },
    ColumnCase {
        index: 1813,
        expected: "BQS",
    },
    ColumnCase {
        index: 1850,
        expected: "BSD",
    },
    ColumnCase {
        index: 1887,
        expected: "BTO",
    },
    ColumnCase {
        index: 1924,
        expected: "BUZ",
    },
    ColumnCase {
        index: 1961,
        expected: "BWK",
    },
    ColumnCase {
        index: 1998,
        expected: "BXV",
    },
    ColumnCase {
        index: 2035,
        expected: "BZG",
    },
    ColumnCase {
        index: 2072,
        expected: "CAR",
    },
    ColumnCase {
        index: 2109,
        expected: "CCC",
    },
    ColumnCase {
        index: 2146,
        expected: "CDN",
    },
    ColumnCase {
        index: 2183,
        expected: "CEY",
    },
    ColumnCase {
        index: 2220,
        expected: "CGJ",
    },
    ColumnCase {
        index: 2257,
        expected: "CHU",
    },
    ColumnCase {
        index: 2294,
        expected: "CJF",
    },
    ColumnCase {
        index: 2331,
        expected: "CKQ",
    },
    ColumnCase {
        index: 2368,
        expected: "CMB",
    },
    ColumnCase {
        index: 2405,
        expected: "CNM",
    },
    ColumnCase {
        index: 2442,
        expected: "COX",
    },
    ColumnCase {
        index: 2479,
        expected: "CQI",
    },
    ColumnCase {
        index: 2516,
        expected: "CRT",
    },
    ColumnCase {
        index: 2553,
        expected: "CTE",
    },
    ColumnCase {
        index: 2590,
        expected: "CUP",
    },
    ColumnCase {
        index: 2627,
        expected: "CWA",
    },
    ColumnCase {
        index: 2664,
        expected: "CXL",
    },
    ColumnCase {
        index: 2701,
        expected: "CYW",
    },
    ColumnCase {
        index: 2738,
        expected: "DAH",
    },
    ColumnCase {
        index: 2775,
        expected: "DBS",
    },
    ColumnCase {
        index: 2812,
        expected: "DDD",
    },
    ColumnCase {
        index: 2849,
        expected: "DEO",
    },
    ColumnCase {
        index: 2886,
        expected: "DFZ",
    },
    ColumnCase {
        index: 2923,
        expected: "DHK",
    },
    ColumnCase {
        index: 2960,
        expected: "DIV",
    },
    ColumnCase {
        index: 2997,
        expected: "DKG",
    },
    ColumnCase {
        index: 3034,
        expected: "DLR",
    },
    ColumnCase {
        index: 3071,
        expected: "DNC",
    },
    ColumnCase {
        index: 3108,
        expected: "DON",
    },
    ColumnCase {
        index: 3145,
        expected: "DPY",
    },
    ColumnCase {
        index: 3182,
        expected: "DRJ",
    },
    ColumnCase {
        index: 3219,
        expected: "DSU",
    },
    ColumnCase {
        index: 3256,
        expected: "DUF",
    },
    ColumnCase {
        index: 3293,
        expected: "DVQ",
    },
    ColumnCase {
        index: 3330,
        expected: "DXB",
    },
    ColumnCase {
        index: 3367,
        expected: "DYM",
    },
    ColumnCase {
        index: 3404,
        expected: "DZX",
    },
    ColumnCase {
        index: 3441,
        expected: "EBI",
    },
    ColumnCase {
        index: 3478,
        expected: "ECT",
    },
    ColumnCase {
        index: 3515,
        expected: "EEE",
    },
    ColumnCase {
        index: 3552,
        expected: "EFP",
    },
    ColumnCase {
        index: 3589,
        expected: "EHA",
    },
    ColumnCase {
        index: 3626,
        expected: "EIL",
    },
    ColumnCase {
        index: 3663,
        expected: "EJW",
    },
    ColumnCase {
        index: 3700,
        expected: "ELH",
    },
    ColumnCase {
        index: 3737,
        expected: "EMS",
    },
    ColumnCase {
        index: 3774,
        expected: "EOD",
    },
    ColumnCase {
        index: 3811,
        expected: "EPO",
    },
    ColumnCase {
        index: 3848,
        expected: "EQZ",
    },
    ColumnCase {
        index: 3885,
        expected: "ESK",
    },
    ColumnCase {
        index: 3922,
        expected: "ETV",
    },
    ColumnCase {
        index: 3959,
        expected: "EVG",
    },
    ColumnCase {
        index: 3996,
        expected: "EWR",
    },
    ColumnCase {
        index: 4033,
        expected: "EYC",
    },
    ColumnCase {
        index: 4070,
        expected: "EZN",
    },
    ColumnCase {
        index: 4107,
        expected: "FAY",
    },
    ColumnCase {
        index: 4144,
        expected: "FCJ",
    },
    ColumnCase {
        index: 4181,
        expected: "FDU",
    },
    ColumnCase {
        index: 4218,
        expected: "FFF",
    },
    ColumnCase {
        index: 4255,
        expected: "FGQ",
    },
    ColumnCase {
        index: 4292,
        expected: "FIB",
    },
    ColumnCase {
        index: 4329,
        expected: "FJM",
    },
    ColumnCase {
        index: 4366,
        expected: "FKX",
    },
    ColumnCase {
        index: 4403,
        expected: "FMI",
    },
    ColumnCase {
        index: 4440,
        expected: "FNT",
    },
    ColumnCase {
        index: 4477,
        expected: "FPE",
    },
    ColumnCase {
        index: 4514,
        expected: "FQP",
    },
    ColumnCase {
        index: 4551,
        expected: "FSA",
    },
    ColumnCase {
        index: 4588,
        expected: "FTL",
    },
    ColumnCase {
        index: 4625,
        expected: "FUW",
    },
    ColumnCase {
        index: 4662,
        expected: "FWH",
    },
    ColumnCase {
        index: 4699,
        expected: "FXS",
    },
    ColumnCase {
        index: 4736,
        expected: "FZD",
    },
    ColumnCase {
        index: 4773,
        expected: "GAO",
    },
    ColumnCase {
        index: 4810,
        expected: "GBZ",
    },
    ColumnCase {
        index: 4847,
        expected: "GDK",
    },
    ColumnCase {
        index: 4884,
        expected: "GEV",
    },
    ColumnCase {
        index: 4921,
        expected: "GGG",
    },
    ColumnCase {
        index: 4958,
        expected: "GHR",
    },
    ColumnCase {
        index: 4995,
        expected: "GJC",
    },
    ColumnCase {
        index: 5032,
        expected: "GKN",
    },
    ColumnCase {
        index: 5069,
        expected: "GLY",
    },
    ColumnCase {
        index: 5106,
        expected: "GNJ",
    },
    ColumnCase {
        index: 5143,
        expected: "GOU",
    },
    ColumnCase {
        index: 5180,
        expected: "GQF",
    },
    ColumnCase {
        index: 5217,
        expected: "GRQ",
    },
    ColumnCase {
        index: 5254,
        expected: "GTB",
    },
    ColumnCase {
        index: 5291,
        expected: "GUM",
    },
    ColumnCase {
        index: 5328,
        expected: "GVX",
    },
    ColumnCase {
        index: 5365,
        expected: "GXI",
    },
    ColumnCase {
        index: 5402,
        expected: "GYT",
    },
    ColumnCase {
        index: 5439,
        expected: "HAE",
    },
    ColumnCase {
        index: 5476,
        expected: "HBP",
    },
    ColumnCase {
        index: 5513,
        expected: "HDA",
    },
    ColumnCase {
        index: 5550,
        expected: "HEL",
    },
    ColumnCase {
        index: 5587,
        expected: "HFW",
    },
    ColumnCase {
        index: 5624,
        expected: "HHH",
    },
    ColumnCase {
        index: 5661,
        expected: "HIS",
    },
    ColumnCase {
        index: 5698,
        expected: "HKD",
    },
    ColumnCase {
        index: 5735,
        expected: "HLO",
    },
    ColumnCase {
        index: 5772,
        expected: "HMZ",
    },
    ColumnCase {
        index: 5809,
        expected: "HOK",
    },
    ColumnCase {
        index: 5846,
        expected: "HPV",
    },
    ColumnCase {
        index: 5883,
        expected: "HRG",
    },
    ColumnCase {
        index: 5920,
        expected: "HSR",
    },
    ColumnCase {
        index: 5957,
        expected: "HUC",
    },
    ColumnCase {
        index: 5994,
        expected: "HVN",
    },
    ColumnCase {
        index: 6031,
        expected: "HWY",
    },
    ColumnCase {
        index: 6068,
        expected: "HYJ",
    },
    ColumnCase {
        index: 6105,
        expected: "HZU",
    },
    ColumnCase {
        index: 6142,
        expected: "IBF",
    },
    ColumnCase {
        index: 6179,
        expected: "ICQ",
    },
    ColumnCase {
        index: 6216,
        expected: "IEB",
    },
    ColumnCase {
        index: 6253,
        expected: "IFM",
    },
    ColumnCase {
        index: 6290,
        expected: "IGX",
    },
    ColumnCase {
        index: 6327,
        expected: "III",
    },
    ColumnCase {
        index: 6364,
        expected: "IJT",
    },
    ColumnCase {
        index: 6401,
        expected: "ILE",
    },
    ColumnCase {
        index: 6438,
        expected: "IMP",
    },
    ColumnCase {
        index: 6475,
        expected: "IOA",
    },
    ColumnCase {
        index: 6512,
        expected: "IPL",
    },
    ColumnCase {
        index: 6549,
        expected: "IQW",
    },
    ColumnCase {
        index: 6586,
        expected: "ISH",
    },
    ColumnCase {
        index: 6623,
        expected: "ITS",
    },
    ColumnCase {
        index: 6660,
        expected: "IVD",
    },
    ColumnCase {
        index: 6697,
        expected: "IWO",
    },
    ColumnCase {
        index: 6734,
        expected: "IXZ",
    },
    ColumnCase {
        index: 6771,
        expected: "IZK",
    },
    ColumnCase {
        index: 6808,
        expected: "JAV",
    },
    ColumnCase {
        index: 6845,
        expected: "JCG",
    },
    ColumnCase {
        index: 6882,
        expected: "JDR",
    },
    ColumnCase {
        index: 6919,
        expected: "JFC",
    },
    ColumnCase {
        index: 6956,
        expected: "JGN",
    },
    ColumnCase {
        index: 6993,
        expected: "JHY",
    },
    ColumnCase {
        index: 7030,
        expected: "JJJ",
    },
    ColumnCase {
        index: 7067,
        expected: "JKU",
    },
    ColumnCase {
        index: 7104,
        expected: "JMF",
    },
    ColumnCase {
        index: 7141,
        expected: "JNQ",
    },
    ColumnCase {
        index: 7178,
        expected: "JPB",
    },
    ColumnCase {
        index: 7215,
        expected: "JQM",
    },
    ColumnCase {
        index: 7252,
        expected: "JRX",
    },
    ColumnCase {
        index: 7289,
        expected: "JTI",
    },
    ColumnCase {
        index: 7326,
        expected: "JUT",
    },
    ColumnCase {
        index: 7363,
        expected: "JWE",
    },
    ColumnCase {
        index: 7400,
        expected: "JXP",
    },
    ColumnCase {
        index: 7437,
        expected: "JZA",
    },
    ColumnCase {
        index: 7474,
        expected: "KAL",
    },
    ColumnCase {
        index: 7511,
        expected: "KBW",
    },
    ColumnCase {
        index: 7548,
        expected: "KDH",
    },
    ColumnCase {
        index: 7585,
        expected: "KES",
    },
    ColumnCase {
        index: 7622,
        expected: "KGD",
    },
    ColumnCase {
        index: 7659,
        expected: "KHO",
    },
    ColumnCase {
        index: 7696,
        expected: "KIZ",
    },
    ColumnCase {
        index: 7733,
        expected: "KKK",
    },
    ColumnCase {
        index: 7770,
        expected: "KLV",
    },
    ColumnCase {
        index: 7807,
        expected: "KNG",
    },
    ColumnCase {
        index: 7844,
        expected: "KOR",
    },
    ColumnCase {
        index: 7881,
        expected: "KQC",
    },
    ColumnCase {
        index: 7918,
        expected: "KRN",
    },
    ColumnCase {
        index: 7955,
        expected: "KSY",
    },
    ColumnCase {
        index: 7992,
        expected: "KUJ",
    },
    ColumnCase {
        index: 8029,
        expected: "KVU",
    },
    ColumnCase {
        index: 8066,
        expected: "KXF",
    },
    ColumnCase {
        index: 8103,
        expected: "KYQ",
    },
    ColumnCase {
        index: 8140,
        expected: "LAB",
    },
    ColumnCase {
        index: 8177,
        expected: "LBM",
    },
    ColumnCase {
        index: 8214,
        expected: "LCX",
    },
    ColumnCase {
        index: 8251,
        expected: "LEI",
    },
    ColumnCase {
        index: 8288,
        expected: "LFT",
    },
    ColumnCase {
        index: 8325,
        expected: "LHE",
    },
    ColumnCase {
        index: 8362,
        expected: "LIP",
    },
    ColumnCase {
        index: 8399,
        expected: "LKA",
    },
    ColumnCase {
        index: 8436,
        expected: "LLL",
    },
    ColumnCase {
        index: 8473,
        expected: "LMW",
    },
    ColumnCase {
        index: 8510,
        expected: "LOH",
    },
    ColumnCase {
        index: 8547,
        expected: "LPS",
    },
    ColumnCase {
        index: 8584,
        expected: "LRD",
    },
    ColumnCase {
        index: 8621,
        expected: "LSO",
    },
    ColumnCase {
        index: 8658,
        expected: "LTZ",
    },
    ColumnCase {
        index: 8695,
        expected: "LVK",
    },
    ColumnCase {
        index: 8732,
        expected: "LWV",
    },
    ColumnCase {
        index: 8769,
        expected: "LYG",
    },
    ColumnCase {
        index: 8806,
        expected: "LZR",
    },
    ColumnCase {
        index: 8843,
        expected: "MBC",
    },
    ColumnCase {
        index: 8880,
        expected: "MCN",
    },
    ColumnCase {
        index: 8917,
        expected: "MDY",
    },
    ColumnCase {
        index: 8954,
        expected: "MFJ",
    },
    ColumnCase {
        index: 8991,
        expected: "MGU",
    },
    ColumnCase {
        index: 9028,
        expected: "MIF",
    },
    ColumnCase {
        index: 9065,
        expected: "MJQ",
    },
    ColumnCase {
        index: 9102,
        expected: "MLB",
    },
    ColumnCase {
        index: 9139,
        expected: "MMM",
    },
    ColumnCase {
        index: 9176,
        expected: "MNX",
    },
    ColumnCase {
        index: 9213,
        expected: "MPI",
    },
    ColumnCase {
        index: 9250,
        expected: "MQT",
    },
    ColumnCase {
        index: 9287,
        expected: "MSE",
    },
    ColumnCase {
        index: 9324,
        expected: "MTP",
    },
    ColumnCase {
        index: 9361,
        expected: "MVA",
    },
    ColumnCase {
        index: 9398,
        expected: "MWL",
    },
    ColumnCase {
        index: 9435,
        expected: "MXW",
    },
    ColumnCase {
        index: 9472,
        expected: "MZH",
    },
    ColumnCase {
        index: 9509,
        expected: "NAS",
    },
    ColumnCase {
        index: 9546,
        expected: "NCD",
    },
    ColumnCase {
        index: 9583,
        expected: "NDO",
    },
    ColumnCase {
        index: 9620,
        expected: "NEZ",
    },
    ColumnCase {
        index: 9657,
        expected: "NGK",
    },
    ColumnCase {
        index: 9694,
        expected: "NHV",
    },
    ColumnCase {
        index: 9731,
        expected: "NJG",
    },
    ColumnCase {
        index: 9768,
        expected: "NKR",
    },
    ColumnCase {
        index: 9805,
        expected: "NMC",
    },
    ColumnCase {
        index: 9842,
        expected: "NNN",
    },
    ColumnCase {
        index: 9879,
        expected: "NOY",
    },
    ColumnCase {
        index: 9916,
        expected: "NQJ",
    },
    ColumnCase {
        index: 9953,
        expected: "NRU",
    },
    ColumnCase {
        index: 9990,
        expected: "NTF",
    },
    ColumnCase {
        index: 10027,
        expected: "NUQ",
    },
    ColumnCase {
        index: 10064,
        expected: "NWB",
    },
    ColumnCase {
        index: 10101,
        expected: "NXM",
    },
    ColumnCase {
        index: 10138,
        expected: "NYX",
    },
    ColumnCase {
        index: 10175,
        expected: "OAI",
    },
    ColumnCase {
        index: 10212,
        expected: "OBT",
    },
    ColumnCase {
        index: 10249,
        expected: "ODE",
    },
    ColumnCase {
        index: 10286,
        expected: "OEP",
    },
    ColumnCase {
        index: 10323,
        expected: "OGA",
    },
    ColumnCase {
        index: 10360,
        expected: "OHL",
    },
    ColumnCase {
        index: 10397,
        expected: "OIW",
    },
    ColumnCase {
        index: 10434,
        expected: "OKH",
    },
    ColumnCase {
        index: 10471,
        expected: "OLS",
    },
    ColumnCase {
        index: 10508,
        expected: "OND",
    },
    ColumnCase {
        index: 10545,
        expected: "OOO",
    },
    ColumnCase {
        index: 10582,
        expected: "OPZ",
    },
    ColumnCase {
        index: 10619,
        expected: "ORK",
    },
    ColumnCase {
        index: 10656,
        expected: "OSV",
    },
    ColumnCase {
        index: 10693,
        expected: "OUG",
    },
    ColumnCase {
        index: 10730,
        expected: "OVR",
    },
    ColumnCase {
        index: 10767,
        expected: "OXC",
    },
    ColumnCase {
        index: 10804,
        expected: "OYN",
    },
    ColumnCase {
        index: 10841,
        expected: "OZY",
    },
    ColumnCase {
        index: 10878,
        expected: "PBJ",
    },
    ColumnCase {
        index: 10915,
        expected: "PCU",
    },
    ColumnCase {
        index: 10952,
        expected: "PEF",
    },
    ColumnCase {
        index: 10989,
        expected: "PFQ",
    },
    ColumnCase {
        index: 11026,
        expected: "PHB",
    },
    ColumnCase {
        index: 11063,
        expected: "PIM",
    },
    ColumnCase {
        index: 11100,
        expected: "PJX",
    },
    ColumnCase {
        index: 11137,
        expected: "PLI",
    },
    ColumnCase {
        index: 11174,
        expected: "PMT",
    },
    ColumnCase {
        index: 11211,
        expected: "POE",
    },
    ColumnCase {
        index: 11248,
        expected: "PPP",
    },
    ColumnCase {
        index: 11285,
        expected: "PRA",
    },
    ColumnCase {
        index: 11322,
        expected: "PSL",
    },
    ColumnCase {
        index: 11359,
        expected: "PTW",
    },
    ColumnCase {
        index: 11396,
        expected: "PVH",
    },
    ColumnCase {
        index: 11433,
        expected: "PWS",
    },
    ColumnCase {
        index: 11470,
        expected: "PYD",
    },
    ColumnCase {
        index: 11507,
        expected: "PZO",
    },
    ColumnCase {
        index: 11544,
        expected: "QAZ",
    },
    ColumnCase {
        index: 11581,
        expected: "QCK",
    },
    ColumnCase {
        index: 11618,
        expected: "QDV",
    },
    ColumnCase {
        index: 11655,
        expected: "QFG",
    },
    ColumnCase {
        index: 11692,
        expected: "QGR",
    },
    ColumnCase {
        index: 11729,
        expected: "QIC",
    },
    ColumnCase {
        index: 11766,
        expected: "QJN",
    },
    ColumnCase {
        index: 11803,
        expected: "QKY",
    },
    ColumnCase {
        index: 11840,
        expected: "QMJ",
    },
    ColumnCase {
        index: 11877,
        expected: "QNU",
    },
    ColumnCase {
        index: 11914,
        expected: "QPF",
    },
    ColumnCase {
        index: 11951,
        expected: "QQQ",
    },
    ColumnCase {
        index: 11988,
        expected: "QSB",
    },
    ColumnCase {
        index: 12025,
        expected: "QTM",
    },
    ColumnCase {
        index: 12062,
        expected: "QUX",
    },
    ColumnCase {
        index: 12099,
        expected: "QWI",
    },
    ColumnCase {
        index: 12136,
        expected: "QXT",
    },
    ColumnCase {
        index: 12173,
        expected: "QZE",
    },
    ColumnCase {
        index: 12210,
        expected: "RAP",
    },
    ColumnCase {
        index: 12247,
        expected: "RCA",
    },
    ColumnCase {
        index: 12284,
        expected: "RDL",
    },
    ColumnCase {
        index: 12321,
        expected: "REW",
    },
    ColumnCase {
        index: 12358,
        expected: "RGH",
    },
    ColumnCase {
        index: 12395,
        expected: "RHS",
    },
    ColumnCase {
        index: 12432,
        expected: "RJD",
    },
    ColumnCase {
        index: 12469,
        expected: "RKO",
    },
    ColumnCase {
        index: 12506,
        expected: "RLZ",
    },
    ColumnCase {
        index: 12543,
        expected: "RNK",
    },
    ColumnCase {
        index: 12580,
        expected: "ROV",
    },
    ColumnCase {
        index: 12617,
        expected: "RQG",
    },
    ColumnCase {
        index: 12654,
        expected: "RRR",
    },
    ColumnCase {
        index: 12691,
        expected: "RTC",
    },
    ColumnCase {
        index: 12728,
        expected: "RUN",
    },
    ColumnCase {
        index: 12765,
        expected: "RVY",
    },
    ColumnCase {
        index: 12802,
        expected: "RXJ",
    },
    ColumnCase {
        index: 12839,
        expected: "RYU",
    },
    ColumnCase {
        index: 12876,
        expected: "SAF",
    },
    ColumnCase {
        index: 12913,
        expected: "SBQ",
    },
    ColumnCase {
        index: 12950,
        expected: "SDB",
    },
    ColumnCase {
        index: 12987,
        expected: "SEM",
    },
    ColumnCase {
        index: 13024,
        expected: "SFX",
    },
    ColumnCase {
        index: 13061,
        expected: "SHI",
    },
    ColumnCase {
        index: 13098,
        expected: "SIT",
    },
    ColumnCase {
        index: 13135,
        expected: "SKE",
    },
    ColumnCase {
        index: 13172,
        expected: "SLP",
    },
    ColumnCase {
        index: 13209,
        expected: "SNA",
    },
    ColumnCase {
        index: 13246,
        expected: "SOL",
    },
    ColumnCase {
        index: 13283,
        expected: "SPW",
    },
    ColumnCase {
        index: 13320,
        expected: "SRH",
    },
    ColumnCase {
        index: 13357,
        expected: "SSS",
    },
    ColumnCase {
        index: 13394,
        expected: "SUD",
    },
    ColumnCase {
        index: 13431,
        expected: "SVO",
    },
    ColumnCase {
        index: 13468,
        expected: "SWZ",
    },
    ColumnCase {
        index: 13505,
        expected: "SYK",
    },
    ColumnCase {
        index: 13542,
        expected: "SZV",
    },
    ColumnCase {
        index: 13579,
        expected: "TBG",
    },
    ColumnCase {
        index: 13616,
        expected: "TCR",
    },
    ColumnCase {
        index: 13653,
        expected: "TEC",
    },
    ColumnCase {
        index: 13690,
        expected: "TFN",
    },
    ColumnCase {
        index: 13727,
        expected: "TGY",
    },
    ColumnCase {
        index: 13764,
        expected: "TIJ",
    },
    ColumnCase {
        index: 13801,
        expected: "TJU",
    },
    ColumnCase {
        index: 13838,
        expected: "TLF",
    },
    ColumnCase {
        index: 13875,
        expected: "TMQ",
    },
    ColumnCase {
        index: 13912,
        expected: "TOB",
    },
    ColumnCase {
        index: 13949,
        expected: "TPM",
    },
    ColumnCase {
        index: 13986,
        expected: "TQX",
    },
    ColumnCase {
        index: 14023,
        expected: "TSI",
    },
    ColumnCase {
        index: 14060,
        expected: "TTT",
    },
    ColumnCase {
        index: 14097,
        expected: "TVE",
    },
    ColumnCase {
        index: 14134,
        expected: "TWP",
    },
    ColumnCase {
        index: 14171,
        expected: "TYA",
    },
    ColumnCase {
        index: 14208,
        expected: "TZL",
    },
    ColumnCase {
        index: 14245,
        expected: "UAW",
    },
    ColumnCase {
        index: 14282,
        expected: "UCH",
    },
    ColumnCase {
        index: 14319,
        expected: "UDS",
    },
    ColumnCase {
        index: 14356,
        expected: "UFD",
    },
    ColumnCase {
        index: 14393,
        expected: "UGO",
    },
    ColumnCase {
        index: 14430,
        expected: "UHZ",
    },
    ColumnCase {
        index: 14467,
        expected: "UJK",
    },
    ColumnCase {
        index: 14504,
        expected: "UKV",
    },
    ColumnCase {
        index: 14541,
        expected: "UMG",
    },
    ColumnCase {
        index: 14578,
        expected: "UNR",
    },
    ColumnCase {
        index: 14615,
        expected: "UPC",
    },
    ColumnCase {
        index: 14652,
        expected: "UQN",
    },
    ColumnCase {
        index: 14689,
        expected: "URY",
    },
    ColumnCase {
        index: 14726,
        expected: "UTJ",
    },
    ColumnCase {
        index: 14763,
        expected: "UUU",
    },
    ColumnCase {
        index: 14800,
        expected: "UWF",
    },
    ColumnCase {
        index: 14837,
        expected: "UXQ",
    },
    ColumnCase {
        index: 14874,
        expected: "UZB",
    },
    ColumnCase {
        index: 14911,
        expected: "VAM",
    },
    ColumnCase {
        index: 14948,
        expected: "VBX",
    },
    ColumnCase {
        index: 14985,
        expected: "VDI",
    },
    ColumnCase {
        index: 15022,
        expected: "VET",
    },
    ColumnCase {
        index: 15059,
        expected: "VGE",
    },
    ColumnCase {
        index: 15096,
        expected: "VHP",
    },
    ColumnCase {
        index: 15133,
        expected: "VJA",
    },
    ColumnCase {
        index: 15170,
        expected: "VKL",
    },
    ColumnCase {
        index: 15207,
        expected: "VLW",
    },
    ColumnCase {
        index: 15244,
        expected: "VNH",
    },
    ColumnCase {
        index: 15281,
        expected: "VOS",
    },
    ColumnCase {
        index: 15318,
        expected: "VQD",
    },
    ColumnCase {
        index: 15355,
        expected: "VRO",
    },
    ColumnCase {
        index: 15392,
        expected: "VSZ",
    },
    ColumnCase {
        index: 15429,
        expected: "VUK",
    },
    ColumnCase {
        index: 15466,
        expected: "VVV",
    },
    ColumnCase {
        index: 15503,
        expected: "VXG",
    },
    ColumnCase {
        index: 15540,
        expected: "VYR",
    },
    ColumnCase {
        index: 15577,
        expected: "WAC",
    },
    ColumnCase {
        index: 15614,
        expected: "WBN",
    },
    ColumnCase {
        index: 15651,
        expected: "WCY",
    },
    ColumnCase {
        index: 15688,
        expected: "WEJ",
    },
    ColumnCase {
        index: 15725,
        expected: "WFU",
    },
    ColumnCase {
        index: 15762,
        expected: "WHF",
    },
    ColumnCase {
        index: 15799,
        expected: "WIQ",
    },
    ColumnCase {
        index: 15836,
        expected: "WKB",
    },
    ColumnCase {
        index: 15873,
        expected: "WLM",
    },
    ColumnCase {
        index: 15910,
        expected: "WMX",
    },
    ColumnCase {
        index: 15947,
        expected: "WOI",
    },
    ColumnCase {
        index: 15984,
        expected: "WPT",
    },
    ColumnCase {
        index: 16021,
        expected: "WRE",
    },
    ColumnCase {
        index: 16058,
        expected: "WSP",
    },
    ColumnCase {
        index: 16095,
        expected: "WUA",
    },
    ColumnCase {
        index: 16132,
        expected: "WVL",
    },
    ColumnCase {
        index: 16169,
        expected: "WWW",
    },
    ColumnCase {
        index: 16206,
        expected: "WYH",
    },
    ColumnCase {
        index: 16243,
        expected: "WZS",
    },
    ColumnCase {
        index: 16280,
        expected: "XBD",
    },
    ColumnCase {
        index: 16317,
        expected: "XCO",
    },
    ColumnCase {
        index: 16354,
        expected: "XDZ",
    },
    ColumnCase {
        index: 16391,
        expected: "XFK",
    },
    ColumnCase {
        index: 16428,
        expected: "XGV",
    },
    ColumnCase {
        index: 16465,
        expected: "XIG",
    },
    ColumnCase {
        index: 16502,
        expected: "XJR",
    },
    ColumnCase {
        index: 16539,
        expected: "XLC",
    },
    ColumnCase {
        index: 16576,
        expected: "XMN",
    },
    ColumnCase {
        index: 16613,
        expected: "XNY",
    },
    ColumnCase {
        index: 16650,
        expected: "XPJ",
    },
    ColumnCase {
        index: 16687,
        expected: "XQU",
    },
    ColumnCase {
        index: 16724,
        expected: "XSF",
    },
    ColumnCase {
        index: 16761,
        expected: "XTQ",
    },
    ColumnCase {
        index: 16798,
        expected: "XVB",
    },
    ColumnCase {
        index: 16835,
        expected: "XWM",
    },
    ColumnCase {
        index: 16872,
        expected: "XXX",
    },
    ColumnCase {
        index: 16909,
        expected: "XZI",
    },
    ColumnCase {
        index: 16946,
        expected: "YAT",
    },
    ColumnCase {
        index: 16983,
        expected: "YCE",
    },
    ColumnCase {
        index: 17020,
        expected: "YDP",
    },
    ColumnCase {
        index: 17057,
        expected: "YFA",
    },
    ColumnCase {
        index: 17094,
        expected: "YGL",
    },
    ColumnCase {
        index: 17131,
        expected: "YHW",
    },
    ColumnCase {
        index: 17168,
        expected: "YJH",
    },
    ColumnCase {
        index: 17205,
        expected: "YKS",
    },
    ColumnCase {
        index: 17242,
        expected: "YMD",
    },
    ColumnCase {
        index: 17279,
        expected: "YNO",
    },
    ColumnCase {
        index: 17316,
        expected: "YOZ",
    },
    ColumnCase {
        index: 17353,
        expected: "YQK",
    },
    ColumnCase {
        index: 17390,
        expected: "YRV",
    },
    ColumnCase {
        index: 17427,
        expected: "YTG",
    },
    ColumnCase {
        index: 17464,
        expected: "YUR",
    },
    ColumnCase {
        index: 17501,
        expected: "YWC",
    },
    ColumnCase {
        index: 17538,
        expected: "YXN",
    },
    ColumnCase {
        index: 17575,
        expected: "YYY",
    },
    ColumnCase {
        index: 17612,
        expected: "ZAJ",
    },
    ColumnCase {
        index: 17649,
        expected: "ZBU",
    },
    ColumnCase {
        index: 17686,
        expected: "ZDF",
    },
    ColumnCase {
        index: 17723,
        expected: "ZEQ",
    },
    ColumnCase {
        index: 17760,
        expected: "ZGB",
    },
    ColumnCase {
        index: 17797,
        expected: "ZHM",
    },
    ColumnCase {
        index: 17834,
        expected: "ZIX",
    },
    ColumnCase {
        index: 17871,
        expected: "ZKI",
    },
    ColumnCase {
        index: 17908,
        expected: "ZLT",
    },
    ColumnCase {
        index: 17945,
        expected: "ZNE",
    },
    ColumnCase {
        index: 17982,
        expected: "ZOP",
    },
    ColumnCase {
        index: 18019,
        expected: "ZQA",
    },
    ColumnCase {
        index: 18056,
        expected: "ZRL",
    },
    ColumnCase {
        index: 18093,
        expected: "ZSW",
    },
    ColumnCase {
        index: 18130,
        expected: "ZUH",
    },
    ColumnCase {
        index: 18167,
        expected: "ZVS",
    },
    ColumnCase {
        index: 18204,
        expected: "ZXD",
    },
    ColumnCase {
        index: 18241,
        expected: "ZYO",
    },
    ColumnCase {
        index: 18278,
        expected: "ZZZ",
    },
    ColumnCase {
        index: 18315,
        expected: "AABK",
    },
    ColumnCase {
        index: 18352,
        expected: "AACV",
    },
    ColumnCase {
        index: 18389,
        expected: "AAEG",
    },
    ColumnCase {
        index: 18426,
        expected: "AAFR",
    },
    ColumnCase {
        index: 18463,
        expected: "AAHC",
    },
    ColumnCase {
        index: 18500,
        expected: "AAIN",
    },
    ColumnCase {
        index: 18537,
        expected: "AAJY",
    },
    ColumnCase {
        index: 18574,
        expected: "AALJ",
    },
    ColumnCase {
        index: 18611,
        expected: "AAMU",
    },
    ColumnCase {
        index: 18648,
        expected: "AAOF",
    },
    ColumnCase {
        index: 18685,
        expected: "AAPQ",
    },
    ColumnCase {
        index: 18722,
        expected: "AARB",
    },
    ColumnCase {
        index: 18759,
        expected: "AASM",
    },
    ColumnCase {
        index: 18796,
        expected: "AATX",
    },
    ColumnCase {
        index: 18833,
        expected: "AAVI",
    },
    ColumnCase {
        index: 18870,
        expected: "AAWT",
    },
    ColumnCase {
        index: 18907,
        expected: "AAYE",
    },
    ColumnCase {
        index: 18944,
        expected: "AAZP",
    },
    ColumnCase {
        index: 18981,
        expected: "ABBA",
    },
    ColumnCase {
        index: 19018,
        expected: "ABCL",
    },
    ColumnCase {
        index: 19055,
        expected: "ABDW",
    },
    ColumnCase {
        index: 19092,
        expected: "ABFH",
    },
    ColumnCase {
        index: 19129,
        expected: "ABGS",
    },
    ColumnCase {
        index: 19166,
        expected: "ABID",
    },
    ColumnCase {
        index: 19203,
        expected: "ABJO",
    },
    ColumnCase {
        index: 19240,
        expected: "ABKZ",
    },
    ];
    #[test]
    fn deterministic_column_label_matrix_round_trips() {
        for case in COLUMN_CASES {
            assert_eq!(column_label(case.index).unwrap(), case.expected);
            assert_eq!(parse_column(case.expected).unwrap(), case.index);
            assert_eq!(parse_column(&case.expected.to_ascii_lowercase()).unwrap(), case.index);
        }
    }
    #[test]
    fn boundary_columns_match_spreadsheet_limits() {
        for (index, expected) in [(1,"A"),(26,"Z"),(27,"AA"),(52,"AZ"),(702,"ZZ"),(703,"AAA"),(16384,"XFD")] {
            assert_eq!(column_label(index).unwrap(), expected);
            assert_eq!(parse_column(expected).unwrap(), index);
        }
        assert_eq!(column_label(0), Err(AddressError::InvalidColumn));
        assert_eq!(column_label(MAX_COLUMN_INDEX + 1), Err(AddressError::OutOfBounds));
    }
    #[test]
    fn a1_round_trip_and_invalid_input_matrix() {
        for case in COLUMN_CASES {
            for row in [1, 2, 10, 99, 1000, MAX_ROW_INDEX] {
                let address = format_a1(case.index, row).unwrap();
                assert_eq!(parse_a1(&address).unwrap(), (case.index, row));
            }
        }
        for bad in ["", "A", "1A", "A0", "A-1", "A1.2", "XFE1", "A1048577"] {
            assert!(parse_a1(bad).is_err(), "accepted {bad}");
        }
    }
    #[test]
    fn checked_parsing_rejects_overflow_and_non_ascii() {
        for bad in ["ZZZZZZZZZZ", "Å", "A١", "A999999999999999999999"] { assert!(parse_a1(bad).is_err()); }
    }
}
