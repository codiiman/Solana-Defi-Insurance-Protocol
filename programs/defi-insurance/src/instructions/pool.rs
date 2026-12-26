use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::constants::{MAX_ASSESSORS, POOL_SEED, PROTOCOL_SEED, VAULT_SEED};
use crate::error::InsuranceError;
use crate::events::PoolCreated;
use crate::state::{CoverageType, InsurancePool, PoolStatus, Protocol};

#[derive(Accounts)]
#[instruction(pool_id: u64)]
pub struct CreatePool<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        seeds = [PROTOCOL_SEED],
        bump = protocol.bump,
        has_one = admin @ InsuranceError::Unauthorized,
        has_one = payment_mint @ InsuranceError::InvalidMint
    )]
    pub protocol: Box<Account<'info, Protocol>>,
    #[account(
        init,
        payer = admin,
        space = 8 + InsurancePool::INIT_SPACE,
        seeds = [POOL_SEED, &pool_id.to_le_bytes()],
        constraint = pool_id == protocol.pool_count @ InsuranceError::InvalidParameter,
        bump
    )]
    pub pool: Box<Account<'info, InsurancePool>>,
    #[account(
        init,
        payer = admin,
        seeds = [VAULT_SEED, pool.key().as_ref()],
        bump,
        token::mint = payment_mint,
        token::authority = pool
    )]
    pub vault: Box<Account<'info, TokenAccount>>,
    pub payment_mint: Box<Account<'info, Mint>>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn create_pool(
    ctx: Context<CreatePool>,
    pool_id: u64,
    name: String,
    coverage_type: CoverageType,
    base_premium_bps: u16,
    min_solvency_bps: u16,
    max_utilization_bps: u16,
    default_deductible_bps: u16,
    withdrawal_cooldown_secs: i64,
    claim_voting_period_secs: i64,
    assessor_threshold: u8,
) -> Result<()> {
    require!(!ctx.accounts.protocol.paused, InsuranceError::ProtocolPaused);
    require!(base_premium_bps > 0 && base_premium_bps <= 10_000, InsuranceError::InvalidParameter);
    require!(min_solvency_bps >= 10_000, InsuranceError::InvalidParameter);
    require!(
        max_utilization_bps > 0 && max_utilization_bps <= 10_000,
        InsuranceError::InvalidParameter
    );
    require!(default_deductible_bps <= 5_000, InsuranceError::InvalidParameter);
    require!(withdrawal_cooldown_secs >= 0, InsuranceError::InvalidParameter);
    require!(claim_voting_period_secs > 0, InsuranceError::InvalidParameter);
    require!(
        assessor_threshold > 0 && (assessor_threshold as usize) <= MAX_ASSESSORS,
        InsuranceError::InvalidParameter
    );

    require!(pool_id == ctx.accounts.protocol.pool_count, InsuranceError::InvalidParameter);
    let pool = &mut ctx.accounts.pool;
    pool.pool_id = pool_id;
    pool.authority = ctx.accounts.admin.key();
    pool.name = InsurancePool::name_bytes(&name)?;
    pool.coverage_type = coverage_type;
    pool.vault = ctx.accounts.vault.key();
    pool.total_capital = 0;
    pool.locked_capital = 0;
    pool.total_shares = 0;
    pool.accrued_premiums = 0;
    pool.paid_claims = 0;
    pool.next_policy_id = 0;
    pool.active_policies = 0;
    pool.base_premium_bps = base_premium_bps;
    pool.min_solvency_bps = min_solvency_bps;
    pool.max_utilization_bps = max_utilization_bps;
    pool.default_deductible_bps = default_deductible_bps;
    pool.withdrawal_cooldown_secs = withdrawal_cooldown_secs;
    pool.claim_voting_period_secs = claim_voting_period_secs;
    pool.assessor_threshold = assessor_threshold;
    pool.assessors = [Pubkey::default(); MAX_ASSESSORS];
    pool.assessor_count = 0;
    pool.status = PoolStatus::Active;
    pool.bump = ctx.bumps.pool;
    pool.vault_bump = ctx.bumps.vault;

    ctx.accounts.protocol.pool_count = pool_id
        .checked_add(1)
        .ok_or(InsuranceError::MathOverflow)?;

    emit!(PoolCreated {
        pool: pool.key(),
        pool_id,
        coverage_type,
        base_premium_bps,
    });
    Ok(())
}

#[derive(Accounts)]
pub struct UpdatePoolParams<'info> {
    pub admin: Signer<'info>,
    #[account(
        seeds = [PROTOCOL_SEED],
        bump = protocol.bump,
        has_one = admin @ InsuranceError::Unauthorized
    )]
    pub protocol: Account<'info, Protocol>,
    #[account(
        mut,
        seeds = [POOL_SEED, pool.pool_id.to_le_bytes().as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, InsurancePool>,
}

pub fn update_pool_params(
    ctx: Context<UpdatePoolParams>,
    base_premium_bps: u16,
    min_solvency_bps: u16,
    max_utilization_bps: u16,
    default_deductible_bps: u16,
    withdrawal_cooldown_secs: i64,
    claim_voting_period_secs: i64,
    assessor_threshold: u8,
    status: PoolStatus,
) -> Result<()> {
    require!(base_premium_bps > 0 && base_premium_bps <= 10_000, InsuranceError::InvalidParameter);
    require!(min_solvency_bps >= 10_000, InsuranceError::InvalidParameter);
    require!(
        max_utilization_bps > 0 && max_utilization_bps <= 10_000,
        InsuranceError::InvalidParameter
    );
    require!(default_deductible_bps <= 5_000, InsuranceError::InvalidParameter);
    require!(claim_voting_period_secs > 0, InsuranceError::InvalidParameter);
    require!(
        assessor_threshold > 0 && assessor_threshold <= ctx.accounts.pool.assessor_count.max(1),
        InsuranceError::InvalidParameter
    );

    let pool = &mut ctx.accounts.pool;
    pool.base_premium_bps = base_premium_bps;
    pool.min_solvency_bps = min_solvency_bps;
    pool.max_utilization_bps = max_utilization_bps;
    pool.default_deductible_bps = default_deductible_bps;
    pool.withdrawal_cooldown_secs = withdrawal_cooldown_secs;
    pool.claim_voting_period_secs = claim_voting_period_secs;
    pool.assessor_threshold = assessor_threshold;
    pool.status = status;
    Ok(())
}

#[derive(Accounts)]
pub struct SetAssessor<'info> {
    pub admin: Signer<'info>,
    #[account(
        seeds = [PROTOCOL_SEED],
        bump = protocol.bump,
        has_one = admin @ InsuranceError::Unauthorized
    )]
    pub protocol: Account<'info, Protocol>,
    #[account(
        mut,
        seeds = [POOL_SEED, pool.pool_id.to_le_bytes().as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, InsurancePool>,
}

pub fn set_assessor(ctx: Context<SetAssessor>, assessor: Pubkey, add: bool) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    if add {
        require!(!pool.is_assessor(&assessor), InsuranceError::InvalidParameter);
        require!(
            (pool.assessor_count as usize) < MAX_ASSESSORS,
            InsuranceError::AssessorSetFull
        );
        let idx = pool.assessor_count as usize;
        pool.assessors[idx] = assessor;
        pool.assessor_count = pool
            .assessor_count
            .checked_add(1)
            .ok_or(InsuranceError::MathOverflow)?;
    } else {
        let count = pool.assessor_count as usize;
        let pos = pool.assessors[..count]
            .iter()
            .position(|key| key == &assessor)
            .ok_or(InsuranceError::AssessorNotFound)?;
        pool.assessors[pos] = pool.assessors[count - 1];
        pool.assessors[count - 1] = Pubkey::default();
        pool.assessor_count -= 1;
        require!(
            pool.assessor_threshold <= pool.assessor_count.max(1),
            InsuranceError::InvalidParameter
        );
    }
    Ok(())
}
