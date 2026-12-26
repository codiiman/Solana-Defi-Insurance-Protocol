use anchor_lang::prelude::*;

use crate::constants::{BPS_DENOMINATOR, SECONDS_PER_YEAR};
use crate::error::InsuranceError;

pub fn checked_mul_div(a: u64, b: u64, denom: u64) -> Result<u64> {
    require!(denom > 0, InsuranceError::DivisionByZero);
    let prod = (a as u128)
        .checked_mul(b as u128)
        .ok_or(InsuranceError::MathOverflow)?;
    let result = prod
        .checked_div(denom as u128)
        .ok_or(InsuranceError::DivisionByZero)?;
    u64::try_from(result).map_err(|_| InsuranceError::MathOverflow.into())
}

pub fn shares_for_deposit(amount: u64, total_capital: u64, total_shares: u64) -> Result<u64> {
    if total_shares == 0 || total_capital == 0 {
        return Ok(amount);
    }
    checked_mul_div(amount, total_shares, total_capital)
}

pub fn tokens_for_shares(shares: u64, total_capital: u64, total_shares: u64) -> Result<u64> {
    require!(total_shares > 0, InsuranceError::InsufficientShares);
    checked_mul_div(shares, total_capital, total_shares)
}

pub fn utilization_bps(locked_capital: u64, total_capital: u64) -> Result<u64> {
    if total_capital == 0 {
        return Ok(0);
    }
    checked_mul_div(locked_capital, BPS_DENOMINATOR, total_capital)
}

pub fn solvency_bps(total_capital: u64, locked_capital: u64) -> Result<u64> {
    if locked_capital == 0 {
        return Ok(u64::MAX);
    }
    checked_mul_div(total_capital, BPS_DENOMINATOR, locked_capital)
}

pub fn quote_premium(
    coverage: u64,
    duration_secs: i64,
    base_premium_bps: u16,
    risk_score: u16,
    locked_capital: u64,
    total_capital: u64,
    protocol_fee_bps: u16,
) -> Result<(u64, u64)> {
    require!(duration_secs > 0, InsuranceError::InvalidDuration);

    let duration_factor_bps = checked_mul_div(
        duration_secs as u64,
        BPS_DENOMINATOR,
        SECONDS_PER_YEAR as u64,
    )?;
    let risk_multiplier_bps = BPS_DENOMINATOR
        .checked_add(risk_score as u64)
        .ok_or(InsuranceError::MathOverflow)?;
    let util = utilization_bps(locked_capital, total_capital.max(1))?;
    let util_squared = checked_mul_div(util, util, BPS_DENOMINATOR)?;
    let util_multiplier_bps = BPS_DENOMINATOR
        .checked_add(util_squared)
        .ok_or(InsuranceError::MathOverflow)?;

    let mut gross = checked_mul_div(coverage, base_premium_bps as u64, BPS_DENOMINATOR)?;
    gross = checked_mul_div(gross, duration_factor_bps, BPS_DENOMINATOR)?;
    gross = checked_mul_div(gross, risk_multiplier_bps, BPS_DENOMINATOR)?;
    gross = checked_mul_div(gross, util_multiplier_bps, BPS_DENOMINATOR)?;

    let fee = checked_mul_div(gross, protocol_fee_bps as u64, BPS_DENOMINATOR)?;
    let premium = gross.checked_add(fee).ok_or(InsuranceError::MathOverflow)?;
    Ok((premium, fee))
}

pub fn claim_payout(amount_requested: u64, coverage_amount: u64, deductible_bps: u16) -> Result<u64> {
    let gross = amount_requested.min(coverage_amount);
    let deductible = checked_mul_div(gross, deductible_bps as u64, BPS_DENOMINATOR)?;
    gross
        .checked_sub(deductible)
        .ok_or(InsuranceError::MathOverflow.into())
}

pub fn available_capital(total_capital: u64, locked_capital: u64) -> Result<u64> {
    total_capital
        .checked_sub(locked_capital)
        .ok_or(InsuranceError::InsufficientCapital.into())
}
