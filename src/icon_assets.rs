//! Fixed public artwork bundles. Never select URLs or pack contents from a bank.
use std::{
    collections::BTreeMap,
    io::{Read, Write},
};
pub type Icons = BTreeMap<i32, String>;

pub fn packs(icons: Icons) -> (Icons, Icons) {
    icons.into_iter().partition(|(id, _)| {
        if crate::planner::gear(*id).is_some() || (31800..=32400).contains(id) {
            return true;
        }
        crate::inventory::public_name(*id).is_some_and(|name| {
            crate::inventory::category(*id, &name) != crate::inventory::Category::Other
                || [" plank", " bar", " nails", " parts"]
                    .iter()
                    .any(|end| name.ends_with(end))
        })
    })
}

pub fn compress(raw: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    gzip.write_all(raw)?;
    gzip.finish()
}

pub(crate) fn decompress(bytes: &[u8]) -> Result<String, String> {
    const MAX_BYTES: u64 = 32_000_000;
    // Single-member gzip packs include the decoded size in their footer.
    // Use it only as an allocation hint and enforce the actual read limit.
    let hint = bytes
        .last_chunk::<4>()
        .map_or(0, |size| u32::from_le_bytes(*size));
    let mut raw = String::with_capacity(if u64::from(hint) <= MAX_BYTES {
        hint as usize + 1
    } else {
        0
    });
    flate2::read::GzDecoder::new(bytes)
        .take(MAX_BYTES + 1)
        .read_to_string(&mut raw)
        .map_err(|_| "Could not decompress artwork.")?;
    if raw.len() as u64 > MAX_BYTES {
        return Err("Artwork exceeds the public pack limit.".into());
    }
    Ok(raw)
}
