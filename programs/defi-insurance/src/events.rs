use anchor_lang::prelude::*;

use crate::state::{ClaimStatus, CoverageType, PolicyStatus};

#[event]
pub struct ProtocolInitialized {
    pub admin: Pubkey,
    pub payment_mint: Pubkey,
    pub treasury: Pubkey,
    pub protocol_fee_bps: u16,
}

#[event]
pub struct PoolCreated {
    pub pool: Pubkey,
    pub pool_id: u64,
    pub coverage_type: CoverageType,
    pub base_premium_bps: u16,
}

#[event]
pub struct CapitalDeposited {
    pub pool: Pubkey,
    pub owner: Pubkey,
    pub amount: u64,
    pub shares_minted: u64,
}

#[event]
pub struct WithdrawalRequested {
    pub pool: Pubkey,
    pub owner: Pubkey,
    pub shares: u64,
    pub unlock_ts: i64,
}

#[event]
pub struct CapitalWithdrawn {
    pub pool: Pubkey,
    pub owner: Pubkey,
    pub shares: u64,
    pub amount: u64,
}

#[event]
pub struct RiskProfileUpdated {
    pub pool: Pubkey,
    pub entity: Pubkey,
    pub risk_score: u16,
    pub max_coverage: u64,
    pub incident_count: u16,
}

#[event]
pub struct PolicyPurchased {
    pub policy: Pubkey,
    pub pool: Pubkey,
    pub holder: Pubkey,
    pub coverage_amount: u64,
    pub premium_paid: u64,
    pub end_ts: i64,
}

#[event]
pub struct PolicyExpired {
    pub policy: Pubkey,
    pub pool: Pubkey,
    pub status: PolicyStatus,
}

#[event]
pub struct ClaimSubmitted {
    pub claim: Pubkey,
    pub policy: Pubkey,
    pub amount_requested: u64,
    pub evidence_hash: [u8; 32],
}

#[event]
pub struct ClaimVoted {
    pub claim: Pubkey,
    pub assessor: Pubkey,
    pub approve: bool,
    pub yes_votes: u8,
    pub no_votes: u8,
}

#[event]
pub struct ClaimFinalized {
    pub claim: Pubkey,
    pub policy: Pubkey,
    pub status: ClaimStatus,
    pub amount_paid: u64,
}
