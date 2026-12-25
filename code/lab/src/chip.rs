//! Puts our certificate into the memory where the firmware keeps its
//! settings. On a PC a person does this in the firmware's own menu. Our PC's
//! memory chip is a file, so the lab can write into it.

use crate::Problem;

/// Kept after power off, for the firmware and the system, and changed only
/// by somebody who has the right key.
const PROTECTED: u32 = 0x27;

// Numbers with names again, in the order of bytes that the chip uses.
const STORE: [u8; 16] = [
    0x78, 0x2c, 0xf3, 0xaa, 0x7b, 0x94, 0x9a, 0x43, 0xa1, 0x80, 0x2e, 0x14,
    0x4e, 0xc3, 0x77, 0x92,
];
const GLOBAL: [u8; 16] = [
    0x61, 0xdf, 0xe4, 0x8b, 0xca, 0x93, 0xd2, 0x11, 0xaa, 0x0d, 0x00, 0xe0,
    0x98, 0x03, 0x2b, 0x8c,
];
const PROGRAMS: [u8; 16] = [
    0xcb, 0xb2, 0x19, 0xd7, 0x3a, 0x3d, 0x96, 0x45, 0xa3, 0xbc, 0xda, 0xd0,
    0x0e, 0x67, 0x65, 0x6f,
];
const CERTIFICATE: [u8; 16] = [
    0xa1, 0x59, 0xc0, 0xa5, 0xe4, 0x94, 0xa7, 0x4a, 0x87, 0xb5, 0xab, 0x15,
    0x5c, 0x2b, 0xf0, 0x72,
];

/// Write the certificate into an empty chip, in three places: `db` says
/// whose programs may start, `KEK` who may change `db`, and `PK` whose
/// computer this is. As soon as `PK` is there, the firmware checks.
pub fn add_certificate(
    chip: &mut [u8],
    certificate: &[u8],
) -> Result<(), Problem> {
    let store = chip.windows(16).position(|bytes| bytes == STORE);
    let store = store.ok_or("the firmware's memory looks unfamiliar")?;
    // The store has a head of 28 bytes. After it comes the first setting.
    let mut place = store + 28;
    for (name, group) in [("db", PROGRAMS), ("KEK", GLOBAL), ("PK", GLOBAL)] {
        let setting = setting(name, group, &list_of_one(certificate));
        let room = chip.get_mut(place..place + setting.len());
        let room = room.ok_or("the firmware's memory is too small")?;
        if room.iter().any(|&byte| byte != 0xff) {
            return Err("the firmware's memory is not empty".to_string());
        }
        room.copy_from_slice(&setting);
        place += setting.len().next_multiple_of(4);
    }
    Ok(())
}

/// One setting, as the firmware stores it.
fn setting(name: &str, group: [u8; 16], value: &[u8]) -> Vec<u8> {
    let name: Vec<u8> = name
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let mut setting = vec![0xaa, 0x55, 0x3f, 0];
    setting.extend(PROTECTED.to_le_bytes());
    // A counter, a time and a key number that we do not need.
    setting.extend([0; 28]);
    setting.extend((name.len() as u32).to_le_bytes());
    setting.extend((value.len() as u32).to_le_bytes());
    setting.extend(group);
    setting.extend(name);
    setting.extend(value);
    setting
}

/// The firmware keeps lists of certificates. Ours has one.
fn list_of_one(certificate: &[u8]) -> Vec<u8> {
    let item = 16 + certificate.len() as u32;
    let mut list = CERTIFICATE.to_vec();
    list.extend((28 + item).to_le_bytes());
    list.extend(0u32.to_le_bytes());
    list.extend(item.to_le_bytes());
    // The owner's number. We have none.
    list.extend([0; 16]);
    list.extend(certificate);
    list
}
