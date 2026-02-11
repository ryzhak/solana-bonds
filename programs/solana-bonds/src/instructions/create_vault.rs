use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};
use crate::constants::{CONFIG_SEED, VAULT_SEED, VAULT_POOL_SEED};
use crate::error::ErrorCode;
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

    // deposit mint
    #[account()]
    pub deposit_mint: Account<'info, Mint>,

    // receipt mint
    #[account(
        constraint = receipt_mint.supply == 0 @ ErrorCode::InvalidReceiptTokenSupply,
        constraint = receipt_mint.mint_authority.unwrap() == vault.key() @ ErrorCode::InvalidReceiptTokenMintAuthority,
        constraint = receipt_mint.is_initialized @ ErrorCode::InvalidReceiptTokenSetup,
        constraint = receipt_mint.decimals == deposit_mint.decimals @ ErrorCode::InvalidReceiptTokenDecimals,
    )]
    pub receipt_mint: Account<'info, Mint>,

    // vault pool
    #[account(
        init,
        payer = signer,
        token::mint = deposit_mint,
        token::authority = vault,
        seeds = [
            VAULT_POOL_SEED.as_bytes(),
            vault.key().as_ref(),
        ],
        bump,
    )]
    pub vault_pool: Account<'info, TokenAccount>,

    // token program
    pub token_program: Program<'info, Token>,

    // system program
    pub system_program: Program<'info, System>,
}

pub fn create_vault(ctx: Context<CreateVault>) -> Result<()> {
    let CreateVault { 
        signer, 
        config, 
        vault, 
        deposit_mint, 
        receipt_mint, 
        vault_pool: _, 
        token_program: _, 
        system_program: _, 
    } = ctx.accounts;

    vault.set_inner(Vault { 
        bump: ctx.bumps.vault, 
        index: config.vaults, 
        creator: signer.key(), 
        deposit_token_mint: deposit_mint.key(), 
        receipt_token_mint: receipt_mint.key(), 
    });

    config.vaults += 1;

    Ok(())
}
