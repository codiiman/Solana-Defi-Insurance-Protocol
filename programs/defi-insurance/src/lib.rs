use anchor_lang::prelude::*;

pub mod constants;
pub mod error;
pub mod events;
pub mod instructions;
pub mod math;
pub mod state;

use instructions::*;
use state::{CoverageType, PoolStatus};

declare_id!("Demo1nsurance111111111111111111111111111111");

#[program]
pub mod defi_insurance {
    use super::*;

    pub fn initialize_protocol(ctx: Context<InitializeProtocol>, protocol_fee_bps: u16) -> Result<()> {
        instructions::protocol::initialize_protocol(ctx, protocol_fee_bps)
    }

    pub fn set_protocol_paused(ctx: Context<SetProtocolPaused>, paused: bool) -> Result<()> {
        instructions::protocol::set_protocol_paused(ctx, paused)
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
        instructions::pool::create_pool(
            ctx,
            pool_id,
            name,
            coverage_type,
            base_premium_bps,
            min_solvency_bps,
            max_utilization_bps,
            default_deductible_bps,
            withdrawal_cooldown_secs,
            claim_voting_period_secs,
            assessor_threshold,
        )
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
        instructions::pool::update_pool_params(
            ctx,
            base_premium_bps,
            min_solvency_bps,
            max_utilization_bps,
            default_deductible_bps,
            withdrawal_cooldown_secs,
            claim_voting_period_secs,
            assessor_threshold,
            status,
        )
    }

    pub fn set_assessor(ctx: Context<SetAssessor>, assessor: Pubkey, add: bool) -> Result<()> {
        instructions::pool::set_assessor(ctx, assessor, add)
    }

    pub fn upsert_risk_profile(
        ctx: Context<UpsertRiskProfile>,
        entity: Pubkey,
        risk_score: u16,
        max_coverage: u64,
        incident_count: u16,
        active: bool,
    ) -> Result<()> {
        instructions::risk::upsert_risk_profile(
            ctx,
            entity,
            risk_score,
            max_coverage,
            incident_count,
            active,
        )
    }

    pub fn deposit_capital(ctx: Context<DepositCapital>, amount: u64) -> Result<()> {
        instructions::capital::deposit_capital(ctx, amount)
    }

    pub fn request_withdrawal(ctx: Context<RequestWithdrawal>, shares: u64) -> Result<()> {
        instructions::capital::request_withdrawal(ctx, shares)
    }

    pub fn cancel_withdrawal(ctx: Context<CancelWithdrawal>) -> Result<()> {
        instructions::capital::cancel_withdrawal(ctx)
    }

    pub fn execute_withdrawal(ctx: Context<ExecuteWithdrawal>) -> Result<()> {
        instructions::capital::execute_withdrawal(ctx)
    }

    pub fn buy_policy(
        ctx: Context<BuyPolicy>,
        policy_id: u64,
        covered_entity: Pubkey,
        coverage_amount: u64,
        duration_secs: i64,
    ) -> Result<()> {
        instructions::policy::buy_policy(ctx, policy_id, covered_entity, coverage_amount, duration_secs)
    }

    pub fn expire_policy(ctx: Context<ExpirePolicy>) -> Result<()> {
        instructions::policy::expire_policy(ctx)
    }

    pub fn submit_claim(
        ctx: Context<SubmitClaim>,
        amount_requested: u64,
        evidence_hash: [u8; 32],
    ) -> Result<()> {
        instructions::claim::submit_claim(ctx, amount_requested, evidence_hash)
    }

    pub fn vote_claim(ctx: Context<VoteClaim>, approve: bool) -> Result<()> {
        instructions::claim::vote_claim(ctx, approve)
    }

    pub fn finalize_claim(ctx: Context<FinalizeClaim>) -> Result<()> {
        instructions::claim::finalize_claim(ctx)
    }
}
