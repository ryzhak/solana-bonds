use anchor_lang::prelude::*;
// use anchor_spl::token::{Mint};
use crate::constants::{CONFIG_SEED, VAULT_SEED};
use crate::state::*;

#[derive(Accounts)]
pub struct CreateVault<'info> {
    // signer
    #[account(mut)]
    pub signer: Signer<'info>,

    // config
    #[account(
        mut,
        seeds = [
            CONFIG_SEED.as_bytes()
        ],
        bump,
    )]
    pub config: Account<'info, Config>,

    // vault
    #[account(
        init,
        seeds = [
            VAULT_SEED.as_bytes(),
            &config.vaults.to_le_bytes()
        ],
        bump,
        payer = signer,
        space = 8 + Vault::INIT_SPACE,
    )]
    pub vault: Account<'info, Vault>,

    // // deposit mint
    // #[account()]
    // pub deposit_mint: Account<'info, Mint>,

    // system program
    pub system_program: Program<'info, System>,
}
