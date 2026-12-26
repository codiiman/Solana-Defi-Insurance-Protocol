use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct RiskProfile {
    pub pool: Pubkey,
    pub entity: Pubkey,
    pub risk_score: u16,
    pub max_coverage: u64,
    pub incident_count: u16,
    pub last_assessed_ts: i64,
    pub assessor: Pubkey,
    pub active: bool,
    pub bump: u8,
}
