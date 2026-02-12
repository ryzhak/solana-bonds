use anchor_lang::prelude::*;

#[constant]
pub const CONFIG_SEED: &str = "config";

#[constant]
pub const VAULT_SEED: &str = "vault";

#[constant]
pub const VAULT_POOL_SEED: &str = "vault_pool";

/// Amount added to deposited amount and receipt token supply in share calculations.
/// Prevents the 1st depositor inflation attack.
#[constant]
pub const VIRTUAL_OFFSET: u64 = 1_000;

#[constant]
pub const SEED: &str = "anchor";
