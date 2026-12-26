use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct UnderwriterPosition {
    pub owner: Pubkey,
    pub pool: Pubkey,
    pub shares: u64,
    pub deposited: u64,
    pub pending_withdraw_shares: u64,
    pub withdraw_unlock_ts: i64,
    pub bump: u8,
}
