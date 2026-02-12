use anchor_lang::prelude::*;
use anchor_lang::{AnchorDeserialize, AnchorSerialize};
use anchor_spl::token::{Mint, Token, TokenAccount};
use crate::constants::{VAULT_SEED};
use crate::{VAULT_POOL_SEED, state::*};

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct DepositArgs {
    pub vault_id: u64,
    pub amount: u64
}

#[derive(Accounts)]
#[instruction(
    args: DepositArgs
)]
pub struct Deposit<'info> {
    // signer
    #[account()]
    pub signer: Signer<'info>,
    // vault
    #[account(
        seeds = [
            VAULT_SEED.as_bytes(),
            &args.vault_id.to_le_bytes()
        ],
        bump
    )]
    pub vault: Account<'info, Vault>,
    // pool
    #[account(
        mut,
        seeds = [
            VAULT_POOL_SEED.as_bytes(),
            vault.key().as_ref()
        ],
        bump
    )]
    pub pool: Account<'info, TokenAccount>,
    // deposit token
    #[account(
        address = vault.deposit_token_mint
    )]
    pub deposit_token: Account<'info, Mint>,
    // signer deposit token account
    #[account(
        mut,
        token::mint = deposit_token,
        token::authority = signer
    )]
    pub signer_deposit_token_account: Account<'info, TokenAccount>,
    // receipt token
    #[account(
        mut,
        address = vault.receipt_token_mint
    )]
    pub receipt_token: Account<'info, Mint>,
    // signer receipt token account
    #[account(
        mut,
        token::mint = receipt_token,
        token::authority = signer
    )]
    pub signer_receipt_token_account: Account<'info, TokenAccount>,
    // token program
    #[account()]
    pub token_program: Program<'info, Token>,
}

pub fn deposit(
    ctx: Context<Deposit>,
    args: DepositArgs
) -> Result<()> {

    let DepositArgs {
        vault_id,
        amount
    } = args;

    let Deposit {
        signer,
        receipt_token,
        signer_receipt_token_account,
        pool,
        signer_deposit_token_account,
        vault,
        token_program,
        deposit_token
    } = ctx.accounts;

    vault.deposit(
        amount, 
        signer, 
        signer_deposit_token_account, 
        pool, 
        token_program
    )?;

    let receipts: u64 = vault.compute_receipt_token(
        amount, 
        pool.amount, 
        receipt_token.supply
    )?;

    vault.mint_receipt_tokens(
        receipts, 
        vault, 
        signer_receipt_token_account, 
        receipt_token, 
        token_program
    )?;

    Ok(())
}
