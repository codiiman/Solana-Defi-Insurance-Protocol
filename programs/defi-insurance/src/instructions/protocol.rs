use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, TokenAccount};

use crate::constants::PROTOCOL_SEED;
use crate::error::InsuranceError;
use crate::events::ProtocolInitialized;
use crate::state::Protocol;

#[derive(Accounts)]
pub struct InitializeProtocol<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + Protocol::INIT_SPACE,
        seeds = [PROTOCOL_SEED],
        bump
    )]
    pub protocol: Account<'info, Protocol>,
    pub payment_mint: Account<'info, Mint>,
    #[account(
        constraint = treasury.mint == payment_mint.key() @ InsuranceError::InvalidMint
    )]
    pub treasury: Account<'info, TokenAccount>,
    pub system_program: Program<'info, System>,
}

pub fn initialize_protocol(ctx: Context<InitializeProtocol>, protocol_fee_bps: u16) -> Result<()> {
    require!(protocol_fee_bps <= 2_000, InsuranceError::InvalidParameter);

    let protocol = &mut ctx.accounts.protocol;
    protocol.admin = ctx.accounts.admin.key();
    protocol.treasury = ctx.accounts.treasury.key();
    protocol.payment_mint = ctx.accounts.payment_mint.key();
    protocol.pool_count = 0;
    protocol.protocol_fee_bps = protocol_fee_bps;
    protocol.paused = false;
    protocol.bump = ctx.bumps.protocol;

    emit!(ProtocolInitialized {
        admin: protocol.admin,
        payment_mint: protocol.payment_mint,
        treasury: protocol.treasury,
        protocol_fee_bps,
    });
    Ok(())
}

#[derive(Accounts)]
pub struct SetProtocolPaused<'info> {
    pub admin: Signer<'info>,
    #[account(
        mut,
        seeds = [PROTOCOL_SEED],
        bump = protocol.bump,
        has_one = admin @ InsuranceError::Unauthorized
    )]
    pub protocol: Account<'info, Protocol>,
}

pub fn set_protocol_paused(ctx: Context<SetProtocolPaused>, paused: bool) -> Result<()> {
    ctx.accounts.protocol.paused = paused;
    Ok(())
}
