//! Golden fixture tests for CKB contract artifacts.
//!
//! Exercises the guide's real parsing and hashing functions against fixed byte
//! vectors so field-order or layout changes fail even when total byte lengths
//! stay the same.

use super::blake160::blake160;
use super::names_type::{self, parse_name_data, ERROR_DATA_LENGTH};
use super::stealth_lock::{
    self, parse_stealth_args, parse_witness_signature, ERROR_ARGS_LENGTH, ERROR_WITNESS,
};
use super::{BLAKE160_LEN, NAME_DATA_LEN, STEALTH_ARGS_LEN, WITNESS_SIGNATURE_LEN};

#[test]
fn stealth_args_round_trips_fixed_byte_vector() {
    // Independent expected fields:
    //   ephemeral_pubkey (33 bytes): 0x02 followed by 0x10..=0x2f
    //   pubkey_hash      (20 bytes): blake160(b"")
    let mut expected_ephemeral = [0u8; 33];
    expected_ephemeral[0] = 0x02;
    for (i, byte) in expected_ephemeral[1..].iter_mut().enumerate() {
        *byte = 0x10 + i as u8;
    }
    let expected_hash = hex::decode("44f4c69744d5f8c55d642062949dcae49bc4e7ef").unwrap();

    let mut serialized = Vec::with_capacity(STEALTH_ARGS_LEN);
    serialized.extend_from_slice(&expected_ephemeral);
    serialized.extend_from_slice(&expected_hash);
    assert_eq!(serialized.len(), STEALTH_ARGS_LEN);

    let (ephemeral, pubkey_hash) = parse_stealth_args(&serialized).unwrap();
    assert_eq!(ephemeral, expected_ephemeral.as_slice());
    assert_eq!(pubkey_hash, expected_hash.as_slice());

    // Swapping the fields must not match the expected field bytes.
    let mut swapped = Vec::with_capacity(STEALTH_ARGS_LEN);
    swapped.extend_from_slice(&expected_hash);
    swapped.extend_from_slice(&expected_ephemeral);
    let (swapped_ephemeral, swapped_hash) = parse_stealth_args(&swapped).unwrap();
    assert_ne!(swapped_ephemeral, expected_ephemeral.as_slice());
    assert_ne!(swapped_hash, expected_hash.as_slice());

    // Wrong lengths are rejected.
    assert_eq!(
        parse_stealth_args(&serialized[..52]),
        Err(ERROR_ARGS_LENGTH)
    );
    let mut too_long = serialized.clone();
    too_long.push(0x00);
    assert_eq!(parse_stealth_args(&too_long), Err(ERROR_ARGS_LENGTH));
}

#[test]
fn witness_signature_round_trips_fixed_byte_vector() {
    // Independent expected fields: r (32 bytes), s (32 bytes), v (1 byte).
    let expected_r: [u8; 32] = core::array::from_fn(|i| 0x20 + i as u8);
    let expected_s: [u8; 32] = core::array::from_fn(|i| 0x60 + i as u8);
    let expected_v: u8 = 0x01;

    let mut serialized = Vec::with_capacity(WITNESS_SIGNATURE_LEN);
    serialized.extend_from_slice(&expected_r);
    serialized.extend_from_slice(&expected_s);
    serialized.push(expected_v);
    assert_eq!(serialized.len(), WITNESS_SIGNATURE_LEN);

    let (r, s, v) = parse_witness_signature(&serialized).unwrap();
    assert_eq!(r, expected_r.as_slice());
    assert_eq!(s, expected_s.as_slice());
    assert_eq!(v, expected_v);

    // Wrong lengths are rejected.
    assert_eq!(
        parse_witness_signature(&serialized[..64]),
        Err(ERROR_WITNESS)
    );
    let mut too_long = serialized.clone();
    too_long.push(0x00);
    assert_eq!(parse_witness_signature(&too_long), Err(ERROR_WITNESS));
}

#[test]
fn name_data_round_trips_fixed_byte_vector() {
    // Independent expected fields:
    //   spending_pubkey (33 bytes): 0x02 followed by 0x01..=0x20
    //   viewing_pubkey  (33 bytes): 0x03 followed by 0xa1..=0xc0
    let mut expected_spending = [0u8; 33];
    expected_spending[0] = 0x02;
    for (i, byte) in expected_spending[1..].iter_mut().enumerate() {
        *byte = 0x01 + i as u8;
    }
    let mut expected_viewing = [0u8; 33];
    expected_viewing[0] = 0x03;
    for (i, byte) in expected_viewing[1..].iter_mut().enumerate() {
        *byte = 0xa1 + i as u8;
    }

    let mut serialized = Vec::with_capacity(NAME_DATA_LEN);
    serialized.extend_from_slice(&expected_spending);
    serialized.extend_from_slice(&expected_viewing);
    assert_eq!(serialized.len(), NAME_DATA_LEN);

    let (spending, viewing) = parse_name_data(&serialized).unwrap();
    assert_eq!(spending, expected_spending.as_slice());
    assert_eq!(viewing, expected_viewing.as_slice());

    // Swapping the pubkeys must not match the expected field bytes.
    let mut swapped = Vec::with_capacity(NAME_DATA_LEN);
    swapped.extend_from_slice(&expected_viewing);
    swapped.extend_from_slice(&expected_spending);
    let (swapped_spending, swapped_viewing) = parse_name_data(&swapped).unwrap();
    assert_ne!(swapped_spending, expected_spending.as_slice());
    assert_ne!(swapped_viewing, expected_viewing.as_slice());

    // Wrong lengths are rejected.
    assert_eq!(parse_name_data(&serialized[..65]), Err(ERROR_DATA_LENGTH));
    let mut too_long = serialized.clone();
    too_long.push(0x00);
    assert_eq!(parse_name_data(&too_long), Err(ERROR_DATA_LENGTH));
}

#[test]
fn blake160_uses_ckb_default_hash_personalization() {
    // Canonical CKB blake160("") = first 20 bytes of blake2b-256("", personal="ckb-default-hash")
    let empty_hash = blake160(b"");
    assert_eq!(empty_hash.len(), BLAKE160_LEN);
    assert_eq!(
        hex::encode(empty_hash),
        "44f4c69744d5f8c55d642062949dcae49bc4e7ef"
    );

    let input = b"test input for blake160";
    let result = blake160(input);
    assert_eq!(result.len(), BLAKE160_LEN);
    assert_eq!(blake160(input), result);
    assert_ne!(blake160(b"different input"), result);
}

#[test]
fn stealth_lock_entry_signature() {
    fn check_signature(_f: fn() -> i8) {}
    check_signature(stealth_lock::program_entry);
}

#[test]
fn names_type_entry_signature() {
    fn check_signature(_f: fn() -> i8) {}
    check_signature(names_type::program_entry);
}
