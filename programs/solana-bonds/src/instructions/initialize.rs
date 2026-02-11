use anchor_lang::prelude::*;
use crate::state::Config;
use crate::constants::{CONFIG_SEED};

#[derive(Accounts)]
pub struct Initialize<'info> {
    // signer
    #[account(mut)]
    pub signer: Signer<'info>,
    // config
    #[account(
        init,
        seeds = [
            CONFIG_SEED.as_bytes()
        ],
        bump,
        space = 8 + Config::INIT_SPACE,
        payer = signer,
    )]
    pub config: Account<'info, Config>,
    // system program
    #[account()]
    pub system_program: Program<'info, System>,
}

pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
    let Initialize {
        signer: _,
        config,
        system_program: _
    } = ctx.accounts;

    config.set_inner(Config { 
        bump: ctx.bumps.config, 
        vaults: 0, 
        frozen: false 
    });
    
    Ok(())
}
