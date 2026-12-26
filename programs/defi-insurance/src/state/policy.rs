use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum PolicyStatus {
    Active,
    Expired,
    Claimed,
    Cancelled,
}

#[account]
#[derive(InitSpace)]
pub struct Policy {
    pub policy_id: u64,
    pub pool: Pubkey,
    pub holder: Pubkey,
    pub covered_entity: Pubkey,
    pub coverage_amount: u64,
    pub premium_paid: u64,
    pub deductible_bps: u16,
    pub start_ts: i64,
    pub end_ts: i64,
    pub status: PolicyStatus,
    pub bump: u8,
}
