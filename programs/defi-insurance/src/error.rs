use anchor_lang::prelude::*;

#[error_code]
pub enum InsuranceError {
    #[msg("Protocol is paused")]
    ProtocolPaused,
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Invalid parameter")]
    InvalidParameter,
    #[msg("Pool is not active")]
    PoolInactive,
    #[msg("Math overflow")]
    MathOverflow,
    #[msg("Insufficient capital")]
    InsufficientCapital,
    #[msg("Utilization cap exceeded")]
    UtilizationExceeded,
    #[msg("Solvency requirement not met")]
    SolvencyBreach,
    #[msg("Risk profile missing or inactive")]
    RiskProfileInactive,
    #[msg("Coverage exceeds entity limit")]
    CoverageExceedsLimit,
    #[msg("Invalid policy duration")]
    InvalidDuration,
    #[msg("Policy is not active")]
    PolicyInactive,
    #[msg("Policy has not expired")]
    PolicyNotExpired,
    #[msg("Policy is outside the coverage window")]
    OutsideCoverageWindow,
    #[msg("Claim already exists for this policy")]
    ClaimAlreadyOpen,
    #[msg("Claim is not open")]
    ClaimNotOpen,
    #[msg("Voting window still open")]
    VotingStillOpen,
    #[msg("Voting window has closed")]
    VotingClosed,
    #[msg("Assessor already voted")]
    AlreadyVoted,
    #[msg("Assessor set is full")]
    AssessorSetFull,
    #[msg("Assessor not found")]
    AssessorNotFound,
    #[msg("Withdrawal already pending")]
    WithdrawalPending,
    #[msg("No withdrawal pending")]
    NoWithdrawalPending,
    #[msg("Withdrawal still cooling down")]
    WithdrawalCoolingDown,
    #[msg("Insufficient shares")]
    InsufficientShares,
    #[msg("Invalid mint")]
    InvalidMint,
    #[msg("Name too long")]
    NameTooLong,
    #[msg("Division by zero")]
    DivisionByZero,
}
