use anchor_lang::prelude::*;

#[constant]
pub const CONFIG_SEED: &[u8] = b"config";

#[constant]
pub const JOB_SEED: &[u8] = b"job";

#[constant]
pub const VAULT_SEED: &[u8] = b"vault";

/// Shortest window (seconds): long enough for a Devnet round trip.
#[constant]
pub const MIN_WINDOW: i64 = 60;

/// Longest window (seconds): money is never locked for long.
#[constant]
pub const MAX_WINDOW: i64 = 30 * 24 * 60 * 60;

/// With a zero deposit the seller risks nothing, so it may hold the price only briefly.
#[constant]
pub const MAX_DELIVER_WINDOW_NO_DEPOSIT: i64 = 24 * 60 * 60;

/// Size of a mint with no extensions (SPL Token and Token-2022 alike).
pub const BASE_MINT_LEN: usize = 82;

pub const ZERO_HASH: [u8; 32] = [0u8; 32];
