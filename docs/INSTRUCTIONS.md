# Instruction account reference

All PDAs use the program id in `Anchor.toml`. Replace it after `anchor keys sync`.

## initialize_protocol

- `admin` signer, payer
- `protocol` PDA `["protocol"]`
- `payment_mint`
- `treasury` token account of `payment_mint`

## create_pool

- `admin`, `protocol`, `payment_mint`
- instruction arg `pool_id` must equal `protocol.pool_count`
- `pool` PDA `["pool", pool_id_le]`
- `vault` PDA `["vault", pool]`, token account owned by `pool`

## deposit_capital

- `owner` signer
- `position` PDA `["position", pool, owner]`
- `owner_ata`, `vault`

## buy_policy

- `holder` signer
- `risk_profile` PDA `["risk", pool, covered_entity]`
- instruction arg `policy_id` must equal `pool.next_policy_id`
- `policy` PDA `["policy", pool, policy_id_le]`
- `holder_ata`, `vault`, `treasury`

## submit_claim

- `claimant` must equal `policy.holder`
- `claim` PDA `["claim", policy]`

## finalize_claim

- permissionless `cranker`
- `claimant_ata` owned by `claim.claimant`
- vault signs with pool PDA seeds
