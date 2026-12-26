use anchor_lang::prelude::*;

use crate::constants::{MAX_ASSESSORS, MAX_POOL_NAME_LEN};

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum CoverageType {
    SmartContract,
    StablecoinDepeg,
    OracleFailure,
    Bridge,
    Custom,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum PoolStatus {
    Active,
    Paused,
    Closed,
}

#[account]
#[derive(InitSpace)]
pub struct InsurancePool {
    pub pool_id: u64,
    pub authority: Pubkey,
    pub name: [u8; MAX_POOL_NAME_LEN],
    pub coverage_type: CoverageType,
    pub vault: Pubkey,
    pub total_capital: u64,
    pub locked_capital: u64,
    pub total_shares: u64,
    pub accrued_premiums: u64,
    pub paid_claims: u64,
    pub next_policy_id: u64,
    pub active_policies: u32,
    pub base_premium_bps: u16,
    pub min_solvency_bps: u16,
    pub max_utilization_bps: u16,
    pub default_deductible_bps: u16,
    pub withdrawal_cooldown_secs: i64,
    pub claim_voting_period_secs: i64,
    pub assessor_threshold: u8,
    pub assessors: [Pubkey; MAX_ASSESSORS],
    pub assessor_count: u8,
    pub status: PoolStatus,
    pub bump: u8,
    pub vault_bump: u8,
}

impl InsurancePool {
    pub fn is_assessor(&self, key: &Pubkey) -> bool {
        self.assessors
            .iter()
            .take(self.assessor_count as usize)
            .any(|assessor| assessor == key)
    }

    pub fn name_bytes(name: &str) -> Result<[u8; MAX_POOL_NAME_LEN]> {
        let bytes = name.as_bytes();
        require!(
            !bytes.is_empty() && bytes.len() <= MAX_POOL_NAME_LEN,
            crate::error::InsuranceError::NameTooLong
        );
        let mut out = [0u8; MAX_POOL_NAME_LEN];
        out[..bytes.len()].copy_from_slice(bytes);
        Ok(out)
    }
}
