//! Puts a signature into a program for the firmware. Such a program has
//! room for one: two numbers near its front say where the signature is.

use crate::Problem;
use crate::der::{
    BYTES, FIELD_0, FIELD_2, LIST, NAME, NOTHING, NUMBER, SET, TEXT_0, pack,
};
use crate::key::{self, Certificate};
use flint::sha256::Fingerprint;

// Names in a signature are numbers that somebody has registered.
const SHA_256: &[u8] = &[0x60, 0x86, 0x48, 1, 0x65, 3, 4, 2, 1];
const RSA: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 1, 1, 1];
const SIGNED_DATA: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 1, 7, 2];
const OF_A_PROGRAM: &[u8] = &[0x2b, 6, 1, 4, 1, 0x82, 0x37, 2, 1, 4];
const PROGRAM_FILE: &[u8] = &[0x2b, 6, 1, 4, 1, 0x82, 0x37, 2, 1, 15];

/// Where the numbers are that a signature changes.
struct Places {
    checksum: usize,
    signature: usize,
}

/// Is there a signature already?
pub fn is_signed(program: &[u8]) -> Result<bool, Problem> {
    let place = places(program)?.signature;
    Ok(program[place..place + 8] != [0; 8])
}

/// The program with our signature at its end.
pub fn add(program: &[u8], owner: &Certificate) -> Result<Vec<u8>, Problem> {
    let mut signed = program.to_vec();
    signed.resize(program.len().next_multiple_of(8), 0);
    let mut signature = make(&fingerprint(&signed)?, owner)?;
    signature.resize(signature.len().next_multiple_of(8), 0);

    let place = places(&signed)?.signature;
    let start = signed.len() as u32;
    let size = signature.len() as u32 + 8;
    signed[place..place + 4].copy_from_slice(&start.to_le_bytes());
    signed[place + 4..place + 8].copy_from_slice(&size.to_le_bytes());
    signed.extend(size.to_le_bytes());
    // Version 2.0, and the kind of signature that the firmware knows.
    signed.extend([0, 2, 2, 0]);
    signed.extend(signature);
    Ok(signed)
}

/// The fingerprint of a program, without the numbers that signing changes.
fn fingerprint(program: &[u8]) -> Result<Fingerprint, Problem> {
    let Places {
        checksum,
        signature,
    } = places(program)?;
    let parts = [
        &program[..checksum],
        &program[checksum + 4..signature],
        &program[signature + 8..],
    ];
    Ok(Fingerprint::of(&parts.concat()))
}

fn places(program: &[u8]) -> Result<Places, Problem> {
    let number = |at: usize| -> Option<usize> {
        let bytes = program.get(at..at + 4)?.try_into().ok()?;
        Some(u32::from_le_bytes(bytes) as usize)
    };
    let header =
        number(60).filter(|&at| program.get(at..at + 4) == Some(b"PE\0\0"));
    let header = header.ok_or("this is not a program for the firmware")?;
    let places = Places {
        checksum: header + 88,
        signature: header + 168,
    };
    if program.len() < places.signature + 8 {
        return Err("the program ends too early".to_string());
    }
    Ok(places)
}

/// The boxes in boxes that say: the owner of this certificate has signed a
/// program with this fingerprint.
fn make(
    program: &Fingerprint,
    owner: &Certificate,
) -> Result<Vec<u8>, Problem> {
    let sha_256 = pack(LIST, &[&pack(NAME, &[SHA_256]), NOTHING]);
    let rsa = pack(LIST, &[&pack(NAME, &[RSA]), NOTHING]);

    // The rules want a file name here, and nobody reads it.
    let no_file_name =
        pack(FIELD_0, &[&pack(FIELD_2, &[&pack(TEXT_0, &[&[]])])]);
    let kind = pack(
        LIST,
        &[
            &pack(NAME, &[PROGRAM_FILE]),
            &pack(LIST, &[&[0x03, 0x01, 0x00], &no_file_name]),
        ],
    );
    let what = pack(LIST, &[&sha_256, &pack(BYTES, &[&program.0])]);
    let message = [kind, what].concat();

    let who = pack(LIST, &[&owner.issuer, &owner.number]);
    let signer = pack(
        LIST,
        &[
            &pack(NUMBER, &[&[1]]),
            &who,
            &sha_256,
            &rsa,
            &pack(BYTES, &[&key::sign(&message)?]),
        ],
    );
    let content = pack(
        LIST,
        &[
            &pack(NAME, &[OF_A_PROGRAM]),
            &pack(FIELD_0, &[&pack(LIST, &[&message])]),
        ],
    );
    let signed_data = pack(
        LIST,
        &[
            &pack(NUMBER, &[&[1]]),
            &pack(SET, &[&sha_256]),
            &content,
            &pack(FIELD_0, &[&owner.bytes]),
            &pack(SET, &[&signer]),
        ],
    );
    Ok(pack(
        LIST,
        &[&pack(NAME, &[SIGNED_DATA]), &pack(FIELD_0, &[&signed_data])],
    ))
}
