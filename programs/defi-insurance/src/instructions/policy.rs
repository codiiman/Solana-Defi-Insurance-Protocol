use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::constants::{
    MAX_POLICY_DURATION_SECS, MIN_POLICY_DURATION_SECS, POLICY_SEED, POOL_SEED, PROTOCOL_SEED,
    RISK_SEED, VAULT_SEED,
};
use crate::error::InsuranceError;
use crate::events::{PolicyExpired, PolicyPurchased};
use crate::math::{available_capital, quote_premium, solvency_bps, utilization_bps};
use crate::state::{InsurancePool, Policy, PolicyStatus, PoolStatus, Protocol, RiskProfile};

#[derive(Accounts)]
#[instruction(policy_id: u64, covered_entity: Pubkey)]
pub struct BuyPolicy<'info> {
    #[account(mut)]
    pub holder: Signer<'info>,
    #[account(
        seeds = [PROTOCOL_SEED],
        bump = protocol.bump,
        has_one = treasury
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
        seeds = [RISK_SEED, pool.key().as_ref(), covered_entity.as_ref()],
        bump = risk_profile.bump,
        constraint = risk_profile.pool == pool.key(),
        constraint = risk_profile.entity == covered_entity
    )]
    pub risk_profile: Account<'info, RiskProfile>,
    #[account(
        init,
        payer = holder,
        space = 8 + Policy::INIT_SPACE,
        seeds = [POLICY_SEED, pool.key().as_ref(), &policy_id.to_le_bytes()],
        constraint = policy_id == pool.next_policy_id @ InsuranceError::InvalidParameter,
        bump
    )]
    pub policy: Account<'info, Policy>,
    #[account(
        mut,
        seeds = [VAULT_SEED, pool.key().as_ref()],
        bump = pool.vault_bump
    )]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut)]
    pub treasury: Account<'info, TokenAccount>,
    #[account(
        mut,
        constraint = holder_ata.owner == holder.key(),
        constraint = holder_ata.mint == protocol.payment_mint @ InsuranceError::InvalidMint
    )]
    pub holder_ata: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn buy_policy(
    ctx: Context<BuyPolicy>,
    policy_id: u64,
    covered_entity: Pubkey,
    coverage_amount: u64,
    duration_secs: i64,
) -> Result<()> {
    require!(policy_id == ctx.accounts.pool.next_policy_id, InsuranceError::InvalidParameter);
    require!(!ctx.accounts.protocol.paused, InsuranceError::ProtocolPaused);
    require!(coverage_amount > 0, InsuranceError::InvalidAmount);
    require!(
        duration_secs >= MIN_POLICY_DURATION_SECS && duration_secs <= MAX_POLICY_DURATION_SECS,
        InsuranceError::InvalidDuration
    );
    require!(
        ctx.accounts.pool.status == PoolStatus::Active,
        InsuranceError::PoolInactive
    );
    require!(ctx.accounts.risk_profile.active, InsuranceError::RiskProfileInactive);
    require!(
        coverage_amount <= ctx.accounts.risk_profile.max_coverage,
        InsuranceError::CoverageExceedsLimit
    );

    let new_locked = ctx
        .accounts
        .pool
        .locked_capital
        .checked_add(coverage_amount)
        .ok_or(InsuranceError::MathOverflow)?;
    let free = available_capital(ctx.accounts.pool.total_capital, ctx.accounts.pool.locked_capital)?;
    require!(coverage_amount <= free, InsuranceError::InsufficientCapital);

    let util = utilization_bps(new_locked, ctx.accounts.pool.total_capital)?;
    require!(
        util <= ctx.accounts.pool.max_utilization_bps as u64,
        InsuranceError::UtilizationExceeded
    );
    let solvency = solvency_bps(ctx.accounts.pool.total_capital, new_locked)?;
    require!(
        solvency >= ctx.accounts.pool.min_solvency_bps as u64,
        InsuranceError::SolvencyBreach
    );

    let (premium, fee) = quote_premium(
        coverage_amount,
        duration_secs,
        ctx.accounts.pool.base_premium_bps,
        ctx.accounts.risk_profile.risk_score,
        ctx.accounts.pool.locked_capital,
        ctx.accounts.pool.total_capital,
        ctx.accounts.protocol.protocol_fee_bps,
    )?;
    require!(premium > 0, InsuranceError::InvalidAmount);

    if fee > 0 {
        token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.holder_ata.to_account_info(),
                    to: ctx.accounts.treasury.to_account_info(),
                    authority: ctx.accounts.holder.to_account_info(),
                },
            ),
            fee,
        )?;
    }

    let net_premium = premium.checked_sub(fee).ok_or(InsuranceError::MathOverflow)?;
    if net_premium > 0 {
        token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.holder_ata.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                    authority: ctx.accounts.holder.to_account_info(),
                },
            ),
            net_premium,
        )?;
    }

    let now = Clock::get()?.unix_timestamp;
    let end_ts = now
        .checked_add(duration_secs)
        .ok_or(InsuranceError::MathOverflow)?;

    let policy_id = ctx.accounts.pool.next_policy_id;
    let policy = &mut ctx.accounts.policy;
    policy.policy_id = policy_id;
    policy.pool = ctx.accounts.pool.key();
    policy.holder = ctx.accounts.holder.key();
    policy.covered_entity = covered_entity;
    policy.coverage_amount = coverage_amount;
    policy.premium_paid = premium;
    policy.deductible_bps = ctx.accounts.pool.default_deductible_bps;
    policy.start_ts = now;
    policy.end_ts = end_ts;
    policy.status = PolicyStatus::Active;
    policy.bump = ctx.bumps.policy;

    let pool = &mut ctx.accounts.pool;
    pool.locked_capital = new_locked;
    pool.total_capital = pool
        .total_capital
        .checked_add(net_premium)
        .ok_or(InsuranceError::MathOverflow)?;
    pool.accrued_premiums = pool
        .accrued_premiums
        .checked_add(net_premium)
        .ok_or(InsuranceError::MathOverflow)?;
    pool.next_policy_id = policy_id
        .checked_add(1)
        .ok_or(InsuranceError::MathOverflow)?;
    pool.active_policies = pool
        .active_policies
        .checked_add(1)
        .ok_or(InsuranceError::MathOverflow)?;

    emit!(PolicyPurchased {
        policy: policy.key(),
        pool: pool.key(),
        holder: policy.holder,
        coverage_amount,
        premium_paid: premium,
        end_ts,
    });
    Ok(())
}

#[derive(Accounts)]
pub struct ExpirePolicy<'info> {
    pub cranker: Signer<'info>,
    #[account(
        mut,
        seeds = [POOL_SEED, pool.pool_id.to_le_bytes().as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, InsurancePool>,
    #[account(
        mut,
        seeds = [POLICY_SEED, pool.key().as_ref(), policy.policy_id.to_le_bytes().as_ref()],
        bump = policy.bump,
        has_one = pool
    )]
    pub policy: Account<'info, Policy>,
}

pub fn expire_policy(ctx: Context<ExpirePolicy>) -> Result<()> {
    require!(
        ctx.accounts.policy.status == PolicyStatus::Active,
        InsuranceError::PolicyInactive
    );
    require!(
        Clock::get()?.unix_timestamp >= ctx.accounts.policy.end_ts,
        InsuranceError::PolicyNotExpired
    );

    ctx.accounts.policy.status = PolicyStatus::Expired;
    let coverage = ctx.accounts.policy.coverage_amount;
    let pool = &mut ctx.accounts.pool;
    pool.locked_capital = pool
        .locked_capital
        .checked_sub(coverage)
        .ok_or(InsuranceError::MathOverflow)?;
    pool.active_policies = pool.active_policies.saturating_sub(1);

    emit!(PolicyExpired {
        policy: ctx.accounts.policy.key(),
        pool: pool.key(),
        status: PolicyStatus::Expired,
    });
    Ok(())
}
