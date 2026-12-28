use ckb_std::ckb_constants::Source;
use ckb_std::high_level::{load_script, load_tx_hash, load_witness_args};

pub const ERROR_ARGS_LENGTH: i8 = 1;
pub const ERROR_WITNESS: i8 = 2;
pub const ERROR_SYSCALL: i8 = 3;
pub const ERROR_UNIMPLEMENTED_VERIFY: i8 = 4;

/// Parses 53-byte stealth lock args into `(ephemeral_pubkey, pubkey_hash)`:
/// - `[0..33]`  ephemeral_pubkey (33-byte compressed secp256k1 public key)
/// - `[33..53]` blake160(stealth_pubkey) (20-byte hash)
pub fn parse_stealth_args(args: &[u8]) -> Result<(&[u8], &[u8]), i8> {
    if args.len() != 53 {
        return Err(ERROR_ARGS_LENGTH);
    }
    Ok((&args[0..33], &args[33..53]))
}

/// Parses a 65-byte witness lock signature into `(r, s, v)`:
/// - `[0..32]`  r
/// - `[32..64]` s
/// - `[64]`     v (recovery id)
pub fn parse_witness_signature(sig: &[u8]) -> Result<(&[u8], &[u8], u8), i8> {
    if sig.len() != 65 {
        return Err(ERROR_WITNESS);
    }
    Ok((&sig[0..32], &sig[32..64], sig[64]))
}

pub fn program_entry() -> i8 {
    let script = match load_script() {
        Ok(script) => script,
        Err(_) => return ERROR_SYSCALL,
    };
    let args = script.args().raw_data();

    // 1. Parse and validate 53-byte args
    // 2. Extract the stealth pubkey hash
    let (_ephemeral_pubkey, _pubkey_hash) = match parse_stealth_args(&args) {
        Ok(parts) => parts,
        Err(err) => return err,
    };

    // 3. Load and parse signature from witness (65 bytes: r || s || v)
    let witness_args = match load_witness_args(0, Source::GroupInput) {
        Ok(w) => w,
        Err(_) => return ERROR_WITNESS,
    };
    let signature = match witness_args.lock().to_opt() {
        Some(sig) => sig.raw_data(),
        None => return ERROR_WITNESS,
    };
    let (_r, _s, _v) = match parse_witness_signature(&signature) {
        Ok(parts) => parts,
        Err(err) => return err,
    };

    // 4. Load transaction hash as the message to verify
    let _tx_hash = match load_tx_hash() {
        Ok(hash) => hash,
        Err(_) => return ERROR_SYSCALL,
    };

    // UNIMPLEMENTED in this guide example — replace before production use:
    // 5. Recover secp256k1 public key from (_tx_hash, (_r, _s, _v))
    // 6. Compute blake160(recovered_pubkey)
    // 7. Compare against _pubkey_hash (e.g. via ckb-auth / secp256k1)
    ERROR_UNIMPLEMENTED_VERIFY
}
