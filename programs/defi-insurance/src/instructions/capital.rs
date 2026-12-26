use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::constants::{POOL_SEED, POSITION_SEED, PROTOCOL_SEED, VAULT_SEED};
use crate::error::InsuranceError;
use crate::events::{CapitalDeposited, CapitalWithdrawn, WithdrawalRequested};
use crate::math::{available_capital, shares_for_deposit, tokens_for_shares};
use crate::state::{InsurancePool, PoolStatus, Protocol, UnderwriterPosition};

#[derive(Accounts)]
pub struct DepositCapital<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        seeds = [PROTOCOL_SEED],
        bump = protocol.bump
    )]
    pub protocol: Account<'info, Protocol>,
    #[account(
        mut,
        seeds = [POOL_SEED, pool.pool_id.to_le_bytes().as_ref()],
        bump = pool.bump,
        has_one = vault
    )]
    pub pool: Account<'info, InsurancePool>,
    #[account(
        init_if_needed,
        payer = owner,
        space = 8 + UnderwriterPosition::INIT_SPACE,
        seeds = [POSITION_SEED, pool.key().as_ref(), owner.key().as_ref()],
        bump
    )]
    pub position: Account<'info, UnderwriterPosition>,
    #[account(
        mut,
        seeds = [VAULT_SEED, pool.key().as_ref()],
        bump = pool.vault_bump
    )]
    pub vault: Account<'info, TokenAccount>,
    #[account(
        mut,
        constraint = owner_ata.owner == owner.key(),
        constraint = owner_ata.mint == protocol.payment_mint @ InsuranceError::InvalidMint
    )]
    pub owner_ata: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn deposit_capital(ctx: Context<DepositCapital>, amount: u64) -> Result<()> {
    require!(!ctx.accounts.protocol.paused, InsuranceError::ProtocolPaused);
    require!(amount > 0, InsuranceError::InvalidAmount);
    require!(
        ctx.accounts.pool.status == PoolStatus::Active,
        InsuranceError::PoolInactive
    );

    let shares = shares_for_deposit(
        amount,
        ctx.accounts.pool.total_capital,
        ctx.accounts.pool.total_shares,
    )?;
    require!(shares > 0, InsuranceError::InvalidAmount);

    token::transfer(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.owner_ata.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
                authority: ctx.accounts.owner.to_account_info(),
            },
        ),
        amount,
    )?;

    let position = &mut ctx.accounts.position;
    if position.owner == Pubkey::default() {
        position.owner = ctx.accounts.owner.key();
        position.pool = ctx.accounts.pool.key();
        position.bump = ctx.bumps.position;
    }
    require!(
        position.owner == ctx.accounts.owner.key(),
        InsuranceError::Unauthorized
    );

    position.shares = position
        .shares
        .checked_add(shares)
        .ok_or(InsuranceError::MathOverflow)?;
    position.deposited = position
        .deposited
        .checked_add(amount)
        .ok_or(InsuranceError::MathOverflow)?;

    let pool = &mut ctx.accounts.pool;
    pool.total_capital = pool
        .total_capital
        .checked_add(amount)
        .ok_or(InsuranceError::MathOverflow)?;
    pool.total_shares = pool
        .total_shares
        .checked_add(shares)
        .ok_or(InsuranceError::MathOverflow)?;

    emit!(CapitalDeposited {
        pool: pool.key(),
        owner: ctx.accounts.owner.key(),
        amount,
        shares_minted: shares,
    });
    Ok(())
}

#[derive(Accounts)]
pub struct RequestWithdrawal<'info> {
    pub owner: Signer<'info>,
    #[account(
        seeds = [POOL_SEED, pool.pool_id.to_le_bytes().as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, InsurancePool>,
    #[account(
        mut,
        seeds = [POSITION_SEED, pool.key().as_ref(), owner.key().as_ref()],
        bump = position.bump,
        has_one = owner @ InsuranceError::Unauthorized,
        has_one = pool
    )]
    pub position: Account<'info, UnderwriterPosition>,
}

pub fn request_withdrawal(ctx: Context<RequestWithdrawal>, shares: u64) -> Result<()> {
    require!(shares > 0, InsuranceError::InvalidAmount);
    let position = &mut ctx.accounts.position;
    require!(
        position.pending_withdraw_shares == 0,
        InsuranceError::WithdrawalPending
    );
    require!(position.shares >= shares, InsuranceError::InsufficientShares);

    let unlock_ts = Clock::get()?
        .unix_timestamp
        .checked_add(ctx.accounts.pool.withdrawal_cooldown_secs)
        .ok_or(InsuranceError::MathOverflow)?;

    position.pending_withdraw_shares = shares;
    position.withdraw_unlock_ts = unlock_ts;

    emit!(WithdrawalRequested {
        pool: ctx.accounts.pool.key(),
        owner: ctx.accounts.owner.key(),
        shares,
        unlock_ts,
    });
    Ok(())
}

#[derive(Accounts)]
pub struct CancelWithdrawal<'info> {
    pub owner: Signer<'info>,
    #[account(
        seeds = [POOL_SEED, pool.pool_id.to_le_bytes().as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, InsurancePool>,
    #[account(
        mut,
        seeds = [POSITION_SEED, pool.key().as_ref(), owner.key().as_ref()],
        bump = position.bump,
        has_one = owner @ InsuranceError::Unauthorized,
        has_one = pool
    )]
    pub position: Account<'info, UnderwriterPosition>,
}

pub fn cancel_withdrawal(ctx: Context<CancelWithdrawal>) -> Result<()> {
    let position = &mut ctx.accounts.position;
    require!(
        position.pending_withdraw_shares > 0,
        InsuranceError::NoWithdrawalPending
    );
    position.pending_withdraw_shares = 0;
    position.withdraw_unlock_ts = 0;
    Ok(())
}

#[derive(Accounts)]
pub struct ExecuteWithdrawal<'info> {
    pub owner: Signer<'info>,
    #[account(
        seeds = [PROTOCOL_SEED],
        bump = protocol.bump
    )]
    pub protocol: Account<'info, Protocol>,
    #[account(
        mut,
        seeds = [POOL_SEED, pool.pool_id.to_le_bytes().as_ref()],
        bump = pool.bump,
        has_one = vault
    )]
    pub pool: Account<'info, InsurancePool>,
    #[account(
        mut,
        seeds = [POSITION_SEED, pool.key().as_ref(), owner.key().as_ref()],
        bump = position.bump,
        has_one = owner @ InsuranceError::Unauthorized,
        has_one = pool
    )]
    pub position: Account<'info, UnderwriterPosition>,
    #[account(
        mut,
        seeds = [VAULT_SEED, pool.key().as_ref()],
        bump = pool.vault_bump
    )]
    pub vault: Account<'info, TokenAccount>,
    #[account(
        mut,
        constraint = owner_ata.owner == owner.key(),
        constraint = owner_ata.mint == protocol.payment_mint @ InsuranceError::InvalidMint
    )]
    pub owner_ata: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn execute_withdrawal(ctx: Context<ExecuteWithdrawal>) -> Result<()> {
    let shares = ctx.accounts.position.pending_withdraw_shares;
    require!(shares > 0, InsuranceError::NoWithdrawalPending);
    require!(
        Clock::get()?.unix_timestamp >= ctx.accounts.position.withdraw_unlock_ts,
        InsuranceError::WithdrawalCoolingDown
    );
    require!(
        ctx.accounts.position.shares >= shares,
        InsuranceError::InsufficientShares
    );

    let amount = tokens_for_shares(
        shares,
        ctx.accounts.pool.total_capital,
        ctx.accounts.pool.total_shares,
    )?;
    let free = available_capital(
        ctx.accounts.pool.total_capital,
        ctx.accounts.pool.locked_capital,
    )?;
    require!(amount <= free, InsuranceError::InsufficientCapital);
    require!(amount > 0, InsuranceError::InvalidAmount);

    let pool_id_bytes = ctx.accounts.pool.pool_id.to_le_bytes();
    let seeds: &[&[u8]] = &[POOL_SEED, pool_id_bytes.as_ref(), &[ctx.accounts.pool.bump]];
    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault.to_account_info(),
                to: ctx.accounts.owner_ata.to_account_info(),
                authority: ctx.accounts.pool.to_account_info(),
            },
            &[seeds],
        ),
        amount,
    )?;

    let position = &mut ctx.accounts.position;
    position.shares = position
        .shares
        .checked_sub(shares)
        .ok_or(InsuranceError::MathOverflow)?;
    position.pending_withdraw_shares = 0;
    position.withdraw_unlock_ts = 0;

    let pool = &mut ctx.accounts.pool;
    pool.total_capital = pool
        .total_capital
        .checked_sub(amount)
        .ok_or(InsuranceError::MathOverflow)?;
    pool.total_shares = pool
        .total_shares
        .checked_sub(shares)
        .ok_or(InsuranceError::MathOverflow)?;

    emit!(CapitalWithdrawn {
        pool: pool.key(),
        owner: ctx.accounts.owner.key(),
        shares,
        amount,
    });
    Ok(())
}
