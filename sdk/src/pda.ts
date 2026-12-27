import { PublicKey } from "@solana/web3.js";
import {
  CLAIM_SEED,
  POLICY_SEED,
  POOL_SEED,
  POSITION_SEED,
  PROTOCOL_SEED,
  RISK_SEED,
  VAULT_SEED,
} from "./constants";

function u64le(value: number | bigint): Buffer {
  const buf = Buffer.alloc(8);
  buf.writeBigUInt64LE(BigInt(value));
  return buf;
}

export function protocolPda(programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([Buffer.from(PROTOCOL_SEED)], programId);
}

export function poolPda(programId: PublicKey, poolId: number | bigint): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from(POOL_SEED), u64le(poolId)],
    programId,
  );
}

export function vaultPda(programId: PublicKey, pool: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from(VAULT_SEED), pool.toBuffer()],
    programId,
  );
}

export function positionPda(
  programId: PublicKey,
  pool: PublicKey,
  owner: PublicKey,
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from(POSITION_SEED), pool.toBuffer(), owner.toBuffer()],
    programId,
  );
}

export function riskPda(
  programId: PublicKey,
  pool: PublicKey,
  entity: PublicKey,
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from(RISK_SEED), pool.toBuffer(), entity.toBuffer()],
    programId,
  );
}

export function policyPda(
  programId: PublicKey,
  pool: PublicKey,
  policyId: number | bigint,
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from(POLICY_SEED), pool.toBuffer(), u64le(policyId)],
    programId,
  );
}

export function claimPda(programId: PublicKey, policy: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from(CLAIM_SEED), policy.toBuffer()],
    programId,
  );
}
