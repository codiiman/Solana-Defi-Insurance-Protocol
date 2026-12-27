import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import {
  createMint,
  createAccount,
  mintTo,
  getAccount,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { Keypair, PublicKey, SystemProgram, SYSVAR_RENT_PUBKEY } from "@solana/web3.js";
import { expect } from "chai";
import {
  claimPda,
  policyPda,
  poolPda,
  positionPda,
  protocolPda,
  quotePremium,
  riskPda,
  vaultPda,
} from "../sdk/src";

describe("defi-insurance", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.DefiInsurance as Program;
  const admin = provider.wallet as anchor.Wallet;

  let paymentMint: PublicKey;
  let treasury: PublicKey;
  let adminAta: PublicKey;
  let underwriter: Keypair;
  let buyer: Keypair;
  let assessorA: Keypair;
  let assessorB: Keypair;
  let underwriterAta: PublicKey;
  let buyerAta: PublicKey;
  let coveredEntity: Keypair;

  const DECIMALS = 6;
  const UNIT = 10 ** DECIMALS;

  before(async () => {
    underwriter = Keypair.generate();
    buyer = Keypair.generate();
    assessorA = Keypair.generate();
    assessorB = Keypair.generate();
    coveredEntity = Keypair.generate();

    const fund = async (kp: Keypair) => {
      const sig = await provider.connection.requestAirdrop(kp.publicKey, 5 * anchor.web3.LAMPORTS_PER_SOL);
      await provider.connection.confirmTransaction(sig);
    };
    await Promise.all([fund(underwriter), fund(buyer), fund(assessorA), fund(assessorB)]);

    paymentMint = await createMint(
      provider.connection,
      admin.payer,
      admin.publicKey,
      null,
      DECIMALS,
    );
    treasury = await createAccount(provider.connection, admin.payer, paymentMint, admin.publicKey);
    adminAta = await createAccount(provider.connection, admin.payer, paymentMint, admin.publicKey);
    underwriterAta = await createAccount(
      provider.connection,
      admin.payer,
      paymentMint,
      underwriter.publicKey,
    );
    buyerAta = await createAccount(provider.connection, admin.payer, paymentMint, buyer.publicKey);

    await mintTo(provider.connection, admin.payer, paymentMint, underwriterAta, admin.publicKey, 1_000_000 * UNIT);
    await mintTo(provider.connection, admin.payer, paymentMint, buyerAta, admin.publicKey, 100_000 * UNIT);
  });

  it("initializes the protocol", async () => {
    const [protocol] = protocolPda(program.programId);
    await program.methods
      .initializeProtocol(100)
      .accounts({
        admin: admin.publicKey,
        protocol,
        paymentMint,
        treasury,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const account = await program.account.protocol.fetch(protocol);
    expect(account.admin.toBase58()).to.equal(admin.publicKey.toBase58());
    expect(account.protocolFeeBps).to.equal(100);
    expect(account.paused).to.equal(false);
  });

  it("creates a pool, assessors, and a risk profile", async () => {
    const [protocol] = protocolPda(program.programId);
    const [pool] = poolPda(program.programId, 0);
    const [vault] = vaultPda(program.programId, pool);

    await program.methods
      .createPool(
        new anchor.BN(0),
        "Smart Contract Cover",
        { smartContract: {} },
        800,
        12_000,
        8_000,
        1_000,
        new anchor.BN(0),
        new anchor.BN(60),
        2,
      )
      .accounts({
        admin: admin.publicKey,
        protocol,
        pool,
        vault,
        paymentMint,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
        rent: SYSVAR_RENT_PUBKEY,
      })
      .rpc();

    await program.methods
      .setAssessor(assessorA.publicKey, true)
      .accounts({ admin: admin.publicKey, protocol, pool })
      .rpc();
    await program.methods
      .setAssessor(assessorB.publicKey, true)
      .accounts({ admin: admin.publicKey, protocol, pool })
      .rpc();

    const [risk] = riskPda(program.programId, pool, coveredEntity.publicKey);
    await program.methods
      .upsertRiskProfile(
        coveredEntity.publicKey,
        2_500,
        new anchor.BN(200_000 * UNIT),
        0,
        true,
      )
      .accounts({
        assessor: assessorA.publicKey,
        protocol,
        pool,
        riskProfile: risk,
        systemProgram: SystemProgram.programId,
      })
      .signers([assessorA])
      .rpc();

    const poolAccount = await program.account.insurancePool.fetch(pool);
    expect(poolAccount.assessorCount).to.equal(2);
    expect(poolAccount.basePremiumBps).to.equal(800);
  });

  it("accepts underwriter capital", async () => {
    const [protocol] = protocolPda(program.programId);
    const [pool] = poolPda(program.programId, 0);
    const [vault] = vaultPda(program.programId, pool);
    const [position] = positionPda(program.programId, pool, underwriter.publicKey);

    await program.methods
      .depositCapital(new anchor.BN(500_000 * UNIT))
      .accounts({
        owner: underwriter.publicKey,
        protocol,
        pool,
        position,
        vault,
        ownerAta: underwriterAta,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([underwriter])
      .rpc();

    const poolAccount = await program.account.insurancePool.fetch(pool);
    expect(poolAccount.totalCapital.toNumber()).to.equal(500_000 * UNIT);
    expect(poolAccount.totalShares.toNumber()).to.equal(500_000 * UNIT);
  });

  it("sells a policy using the on-chain premium curve", async () => {
    const [protocol] = protocolPda(program.programId);
    const [pool] = poolPda(program.programId, 0);
    const [vault] = vaultPda(program.programId, pool);
    const [risk] = riskPda(program.programId, pool, coveredEntity.publicKey);
    const [policy] = policyPda(program.programId, pool, 0);

    const coverage = 50_000 * UNIT;
    const duration = 30 * 24 * 60 * 60;
    const quote = quotePremium({
      coverage: BigInt(coverage),
      durationSecs: duration,
      basePremiumBps: 800,
      riskScore: 2_500,
      lockedCapital: 0n,
      totalCapital: BigInt(500_000 * UNIT),
      protocolFeeBps: 100,
    });

    await program.methods
      .buyPolicy(
        new anchor.BN(0),
        coveredEntity.publicKey,
        new anchor.BN(coverage),
        new anchor.BN(duration),
      )
      .accounts({
        holder: buyer.publicKey,
        protocol,
        pool,
        riskProfile: risk,
        policy,
        vault,
        treasury,
        holderAta: buyerAta,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([buyer])
      .rpc();

    const policyAccount = await program.account.policy.fetch(policy);
    expect(policyAccount.coverageAmount.toNumber()).to.equal(coverage);
    expect(policyAccount.premiumPaid.toNumber()).to.equal(Number(quote.premium));

    const poolAccount = await program.account.insurancePool.fetch(pool);
    expect(poolAccount.lockedCapital.toNumber()).to.equal(coverage);
  });

  it("pays an approved claim after assessor votes", async () => {
    const [protocol] = protocolPda(program.programId);
    const [pool] = poolPda(program.programId, 0);
    const [vault] = vaultPda(program.programId, pool);
    const [policy] = policyPda(program.programId, pool, 0);
    const [claim] = claimPda(program.programId, policy);

    const evidence = Buffer.alloc(32, 7);
    await program.methods
      .submitClaim(new anchor.BN(20_000 * UNIT), Array.from(evidence))
      .accounts({
        claimant: buyer.publicKey,
        protocol,
        pool,
        policy,
        claim,
        systemProgram: SystemProgram.programId,
      })
      .signers([buyer])
      .rpc();

    await program.methods
      .voteClaim(true)
      .accounts({ assessor: assessorA.publicKey, pool, claim })
      .signers([assessorA])
      .rpc();
    await program.methods
      .voteClaim(true)
      .accounts({ assessor: assessorB.publicKey, pool, claim })
      .signers([assessorB])
      .rpc();

    const before = await getAccount(provider.connection, buyerAta);
    await program.methods
      .finalizeClaim()
      .accounts({
        cranker: admin.publicKey,
        protocol,
        pool,
        policy,
        claim,
        vault,
        claimantAta: buyerAta,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    const after = await getAccount(provider.connection, buyerAta);
    const claimAccount = await program.account.claim.fetch(claim);
    expect(claimAccount.status).to.deep.equal({ paid: {} });
    expect(Number(after.amount - before.amount)).to.equal(claimAccount.amountApproved.toNumber());
  });
});
