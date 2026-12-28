use ckb_std::ckb_constants::Source;
use ckb_std::ckb_types::prelude::*;
use ckb_std::error::SysError;
use ckb_std::high_level::{load_cell_data, load_cell_type, load_script};

pub const ERROR_DATA_LENGTH: i8 = 1;
pub const ERROR_SYSCALL: i8 = 2;

/// Parses 66-byte name Cell data into `(spending_pubkey, viewing_pubkey)`:
/// - `[0..33]`  spending_pubkey (33-byte compressed secp256k1 public key)
/// - `[33..66]` viewing_pubkey  (33-byte compressed secp256k1 public key)
pub fn parse_name_data(data: &[u8]) -> Result<(&[u8], &[u8]), i8> {
    if data.len() != 66 {
        return Err(ERROR_DATA_LENGTH);
    }
    Ok((&data[0..33], &data[33..66]))
}

pub fn program_entry() -> i8 {
    let script = match load_script() {
        Ok(script) => script,
        Err(_) => return ERROR_SYSCALL,
    };

    let mut has_input = false;
    let mut has_output = false;

    // Check inputs for Cells with this type script
    for i in 0.. {
        match load_cell_type(i, Source::GroupInput) {
            Ok(Some(t)) if t.as_slice() == script.as_slice() => {
                has_input = true;
                break;
            }
            Err(SysError::IndexOutOfBound) => break,
            _ => continue,
        }
    }

    // Check outputs for Cells with this type script
    for i in 0.. {
        match load_cell_type(i, Source::GroupOutput) {
            Ok(Some(t)) if t.as_slice() == script.as_slice() => {
                has_output = true;
                // Validate and parse 66-byte Cell data: spending_pubkey || viewing_pubkey
                let data = match load_cell_data(i, Source::GroupOutput) {
                    Ok(data) => data,
                    Err(_) => return ERROR_SYSCALL,
                };
                if let Err(err) = parse_name_data(&data) {
                    return err;
                }
                break;
            }
            Err(SysError::IndexOutOfBound) => break,
            _ => continue,
        }
    }

    // Create: output exists, no input -> OK (CKB prevents duplicate type scripts)
    // Update: both exist -> OK (lock script on input already verified)
    // Destroy: input exists, no output -> OK (lock script on input already verified)
    if has_output || has_input {
        0
    } else {
        ERROR_SYSCALL
    }
}
