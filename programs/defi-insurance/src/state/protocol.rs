use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Protocol {
    pub admin: Pubkey,
    pub treasury: Pubkey,
    pub payment_mint: Pubkey,
    pub pool_count: u64,
    pub protocol_fee_bps: u16,
    pub paused: bool,
    pub bump: u8,
}
