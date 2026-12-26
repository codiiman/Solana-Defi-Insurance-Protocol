pub const BPS_DENOMINATOR: u64 = 10_000;
pub const SECONDS_PER_YEAR: i64 = 365 * 24 * 60 * 60;
pub const MAX_POOL_NAME_LEN: usize = 32;
pub const MAX_ASSESSORS: usize = 8;
pub const MAX_RISK_SCORE: u16 = 10_000;
pub const MIN_POLICY_DURATION_SECS: i64 = 24 * 60 * 60;
pub const MAX_POLICY_DURATION_SECS: i64 = 365 * 24 * 60 * 60;

pub const PROTOCOL_SEED: &[u8] = b"protocol";
pub const POOL_SEED: &[u8] = b"pool";
pub const VAULT_SEED: &[u8] = b"vault";
pub const POSITION_SEED: &[u8] = b"position";
pub const RISK_SEED: &[u8] = b"risk";
pub const POLICY_SEED: &[u8] = b"policy";
pub const CLAIM_SEED: &[u8] = b"claim";
