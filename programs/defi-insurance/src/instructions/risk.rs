use anchor_lang::prelude::*;

use crate::constants::{MAX_RISK_SCORE, POOL_SEED, PROTOCOL_SEED, RISK_SEED};
use crate::error::InsuranceError;
use crate::events::RiskProfileUpdated;
use crate::state::{InsurancePool, PoolStatus, Protocol, RiskProfile};

#[derive(Accounts)]
#[instruction(entity: Pubkey)]
pub struct UpsertRiskProfile<'info> {
    #[account(mut)]
    pub assessor: Signer<'info>,
    #[account(
        seeds = [PROTOCOL_SEED],
        bump = protocol.bump
    )]
    pub protocol: Account<'info, Protocol>,
    #[account(
        seeds = [POOL_SEED, pool.pool_id.to_le_bytes().as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, InsurancePool>,
    #[account(
        init_if_needed,
        payer = assessor,
        space = 8 + RiskProfile::INIT_SPACE,
        seeds = [RISK_SEED, pool.key().as_ref(), entity.as_ref()],
        bump
    )]
    pub risk_profile: Account<'info, RiskProfile>,
    pub system_program: Program<'info, System>,
}

pub fn upsert_risk_profile(
    ctx: Context<UpsertRiskProfile>,
    entity: Pubkey,
    risk_score: u16,
    max_coverage: u64,
    incident_count: u16,
    active: bool,
) -> Result<()> {
    require!(risk_score <= MAX_RISK_SCORE, InsuranceError::InvalidParameter);
    require!(max_coverage > 0, InsuranceError::InvalidAmount);
    require!(
        ctx.accounts.pool.status == PoolStatus::Active,
        InsuranceError::PoolInactive
    );

    let is_admin = ctx.accounts.assessor.key() == ctx.accounts.protocol.admin;
    let is_assessor = ctx.accounts.pool.is_assessor(&ctx.accounts.assessor.key());
    require!(is_admin || is_assessor, InsuranceError::Unauthorized);

    let profile = &mut ctx.accounts.risk_profile;
    profile.pool = ctx.accounts.pool.key();
    profile.entity = entity;
    profile.risk_score = risk_score;
    profile.max_coverage = max_coverage;
    profile.incident_count = incident_count;
    profile.last_assessed_ts = Clock::get()?.unix_timestamp;
    profile.assessor = ctx.accounts.assessor.key();
    profile.active = active;
    profile.bump = ctx.bumps.risk_profile;

    emit!(RiskProfileUpdated {
        pool: profile.pool,
        entity,
        risk_score,
        max_coverage,
        incident_count,
    });
    Ok(())
}
