use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::constants::{CLAIM_SEED, POOL_SEED, PROTOCOL_SEED, VAULT_SEED};
use crate::error::InsuranceError;
use crate::events::{ClaimFinalized, ClaimSubmitted, ClaimVoted};
use crate::math::claim_payout;
use crate::state::{Claim, ClaimStatus, InsurancePool, Policy, PolicyStatus, Protocol};

#[derive(Accounts)]
pub struct SubmitClaim<'info> {
    #[account(mut)]
    pub claimant: Signer<'info>,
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
        mut,
        constraint = policy.pool == pool.key(),
        constraint = policy.holder == claimant.key() @ InsuranceError::Unauthorized
    )]
    pub policy: Account<'info, Policy>,
    #[account(
        init,
        payer = claimant,
        space = 8 + Claim::INIT_SPACE,
        seeds = [CLAIM_SEED, policy.key().as_ref()],
        bump
    )]
    pub claim: Account<'info, Claim>,
    pub system_program: Program<'info, System>,
}

pub fn submit_claim(
    ctx: Context<SubmitClaim>,
    amount_requested: u64,
    evidence_hash: [u8; 32],
) -> Result<()> {
    require!(!ctx.accounts.protocol.paused, InsuranceError::ProtocolPaused);
    require!(amount_requested > 0, InsuranceError::InvalidAmount);
    require!(
        ctx.accounts.policy.status == PolicyStatus::Active,
        InsuranceError::PolicyInactive
    );

    let now = Clock::get()?.unix_timestamp;
    require!(
        now >= ctx.accounts.policy.start_ts && now <= ctx.accounts.policy.end_ts,
        InsuranceError::OutsideCoverageWindow
    );
    require!(
        amount_requested <= ctx.accounts.policy.coverage_amount,
        InsuranceError::CoverageExceedsLimit
    );

    let voting_end_ts = now
        .checked_add(ctx.accounts.pool.claim_voting_period_secs)
        .ok_or(InsuranceError::MathOverflow)?;

    let claim = &mut ctx.accounts.claim;
    claim.policy = ctx.accounts.policy.key();
    claim.pool = ctx.accounts.pool.key();
    claim.claimant = ctx.accounts.claimant.key();
    claim.amount_requested = amount_requested;
    claim.amount_approved = 0;
    claim.evidence_hash = evidence_hash;
    claim.submitted_ts = now;
    claim.voting_end_ts = voting_end_ts;
    claim.yes_votes = 0;
    claim.no_votes = 0;
    claim.voters = [Pubkey::default(); crate::constants::MAX_ASSESSORS];
    claim.vote_count = 0;
    claim.status = ClaimStatus::Open;
    claim.bump = ctx.bumps.claim;

    emit!(ClaimSubmitted {
        claim: claim.key(),
        policy: claim.policy,
        amount_requested,
        evidence_hash,
    });
    Ok(())
}

#[derive(Accounts)]
pub struct VoteClaim<'info> {
    pub assessor: Signer<'info>,
    #[account(
        seeds = [POOL_SEED, pool.pool_id.to_le_bytes().as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, InsurancePool>,
    #[account(
        mut,
        seeds = [CLAIM_SEED, claim.policy.as_ref()],
        bump = claim.bump,
        constraint = claim.pool == pool.key()
    )]
    pub claim: Account<'info, Claim>,
}

pub fn vote_claim(ctx: Context<VoteClaim>, approve: bool) -> Result<()> {
    require!(
        ctx.accounts.claim.status == ClaimStatus::Open,
        InsuranceError::ClaimNotOpen
    );
    require!(
        ctx.accounts.pool.is_assessor(&ctx.accounts.assessor.key()),
        InsuranceError::Unauthorized
    );
    require!(
        Clock::get()?.unix_timestamp <= ctx.accounts.claim.voting_end_ts,
        InsuranceError::VotingClosed
    );
    require!(
        !ctx.accounts.claim.has_voted(&ctx.accounts.assessor.key()),
        InsuranceError::AlreadyVoted
    );

    let claim = &mut ctx.accounts.claim;
    let idx = claim.vote_count as usize;
    require!(
        idx < crate::constants::MAX_ASSESSORS,
        InsuranceError::AssessorSetFull
    );
    claim.voters[idx] = ctx.accounts.assessor.key();
    claim.vote_count = claim
        .vote_count
        .checked_add(1)
        .ok_or(InsuranceError::MathOverflow)?;
    if approve {
        claim.yes_votes = claim
            .yes_votes
            .checked_add(1)
            .ok_or(InsuranceError::MathOverflow)?;
    } else {
        claim.no_votes = claim
            .no_votes
            .checked_add(1)
            .ok_or(InsuranceError::MathOverflow)?;
    }

    emit!(ClaimVoted {
        claim: claim.key(),
        assessor: ctx.accounts.assessor.key(),
        approve,
        yes_votes: claim.yes_votes,
        no_votes: claim.no_votes,
    });
    Ok(())
}

#[derive(Accounts)]
pub struct FinalizeClaim<'info> {
    pub cranker: Signer<'info>,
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
        constraint = policy.pool == pool.key(),
        constraint = policy.key() == claim.policy
    )]
    pub policy: Account<'info, Policy>,
    #[account(
        mut,
        seeds = [CLAIM_SEED, policy.key().as_ref()],
        bump = claim.bump
    )]
    pub claim: Account<'info, Claim>,
    #[account(
        mut,
        seeds = [VAULT_SEED, pool.key().as_ref()],
        bump = pool.vault_bump
    )]
    pub vault: Account<'info, TokenAccount>,
    #[account(
        mut,
        constraint = claimant_ata.owner == claim.claimant,
        constraint = claimant_ata.mint == protocol.payment_mint @ InsuranceError::InvalidMint
    )]
    pub claimant_ata: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn finalize_claim(ctx: Context<FinalizeClaim>) -> Result<()> {
    require!(
        ctx.accounts.claim.status == ClaimStatus::Open,
        InsuranceError::ClaimNotOpen
    );

    let now = Clock::get()?.unix_timestamp;
    let all_voted = ctx.accounts.claim.vote_count >= ctx.accounts.pool.assessor_count
        && ctx.accounts.pool.assessor_count > 0;
    require!(
        now >= ctx.accounts.claim.voting_end_ts || all_voted,
        InsuranceError::VotingStillOpen
    );

    let approved = ctx.accounts.claim.yes_votes >= ctx.accounts.pool.assessor_threshold;
    let coverage = ctx.accounts.policy.coverage_amount;

    if approved {
        let payout = claim_payout(
            ctx.accounts.claim.amount_requested,
            coverage,
            ctx.accounts.policy.deductible_bps,
        )?;
        let payout = payout.min(ctx.accounts.pool.total_capital).min(ctx.accounts.vault.amount);
        require!(payout > 0, InsuranceError::InvalidAmount);

        let pool_id_bytes = ctx.accounts.pool.pool_id.to_le_bytes();
        let seeds: &[&[u8]] = &[POOL_SEED, pool_id_bytes.as_ref(), &[ctx.accounts.pool.bump]];
        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.claimant_ata.to_account_info(),
                    authority: ctx.accounts.pool.to_account_info(),
                },
                &[seeds],
            ),
            payout,
        )?;

        ctx.accounts.claim.amount_approved = payout;
        ctx.accounts.claim.status = ClaimStatus::Paid;
        ctx.accounts.policy.status = PolicyStatus::Claimed;

        let pool = &mut ctx.accounts.pool;
        pool.total_capital = pool.total_capital.saturating_sub(payout);
        pool.locked_capital = pool.locked_capital.saturating_sub(coverage);
        pool.paid_claims = pool
            .paid_claims
            .checked_add(payout)
            .ok_or(InsuranceError::MathOverflow)?;
        pool.active_policies = pool.active_policies.saturating_sub(1);
    } else {
        ctx.accounts.claim.status = ClaimStatus::Rejected;
        // Policy stays active so the holder remains covered for the rest of the term.
    }

    emit!(ClaimFinalized {
        claim: ctx.accounts.claim.key(),
        policy: ctx.accounts.policy.key(),
        status: ctx.accounts.claim.status,
        amount_paid: ctx.accounts.claim.amount_approved,
    });
    Ok(())
}
