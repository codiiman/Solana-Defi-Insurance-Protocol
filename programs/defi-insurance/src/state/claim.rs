use anchor_lang::prelude::*;

use crate::constants::MAX_ASSESSORS;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum ClaimStatus {
    Open,
    Approved,
    Rejected,
    Paid,
}

#[account]
#[derive(InitSpace)]
pub struct Claim {
    pub policy: Pubkey,
    pub pool: Pubkey,
    pub claimant: Pubkey,
    pub amount_requested: u64,
    pub amount_approved: u64,
    pub evidence_hash: [u8; 32],
    pub submitted_ts: i64,
    pub voting_end_ts: i64,
    pub yes_votes: u8,
    pub no_votes: u8,
    pub voters: [Pubkey; MAX_ASSESSORS],
    pub vote_count: u8,
    pub status: ClaimStatus,
    pub bump: u8,
}

impl Claim {
    pub fn has_voted(&self, key: &Pubkey) -> bool {
        self.voters
            .iter()
            .take(self.vote_count as usize)
            .any(|voter| voter == key)
    }
}
