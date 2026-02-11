use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub bump: u8,
    pub index: u64,
    pub creator: Pubkey,
    pub deposit_token_mint: Pubkey,
    pub receipt_token_mint: Pubkey,
}