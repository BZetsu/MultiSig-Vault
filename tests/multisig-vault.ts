import * as anchor from "@anchor-lang/core";
import { Program } from "@anchor-lang/core";
import { Keypair, PublicKey, LAMPORTS_PER_SOL } from "@solana/web3.js";
import { expect } from "chai";
import BN from "bn.js";

describe("multisig-vault", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.multisigVault as Program;
  const programId = program.programId;
  const creator = provider.wallet.publicKey;
  const signer2 = Keypair.generate();
  const signer3 = Keypair.generate();
  let vaultPda: PublicKey;
  let authorityPda: PublicKey;
  let proposal0Pda: PublicKey;

  before("airdrop and init", async () => {
    const sig2 = await provider.connection.requestAirdrop(
      signer2.publicKey,
      LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(sig2);
    const sig3 = await provider.connection.requestAirdrop(
      signer3.publicKey,
      LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(sig3);

    [vaultPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), creator.toBuffer()],
      programId
    );
    [authorityPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("authority"), vaultPda.toBuffer()],
      programId
    );

    await program.methods
      .initializeVault(
        [creator, signer2.publicKey, signer3.publicKey],
        2,
        new BN(2 * LAMPORTS_PER_SOL),
        new BN(123456)
      )
      .accounts({
        creator,
        vault: vaultPda,
        authority: authorityPda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();
  });

  it("deposit 3 SOL", async () => {
    await program.methods
      .deposit(new BN(3 * LAMPORTS_PER_SOL))
      .accounts({
        depositor: creator,
        vault: vaultPda,
        authority: authorityPda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    const balance = await provider.connection.getBalance(authorityPda);
    expect(balance).to.be.at.least(3 * LAMPORTS_PER_SOL);
  });

  it("create proposal and approve", async () => {
    [proposal0Pda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("proposal"),
        vaultPda.toBuffer(),
        Buffer.alloc(8, 0),
      ],
      programId
    );

    await program.methods
      .createProposal(
        signer3.publicKey,
        new BN(0.5 * LAMPORTS_PER_SOL)
      )
      .accounts({
        proposer: creator,
        vault: vaultPda,
        proposal: proposal0Pda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    await program.methods
      .approveProposal()
      .accounts({
        vault: vaultPda,
        proposal: proposal0Pda,
        approver: signer2.publicKey,
      })
      .signers([signer2])
      .rpc();
  });

  it("execute withdrawal with correct TOTP", async () => {
    const beforeBalance = await provider.connection.getBalance(
      signer3.publicKey
    );

    await program.methods
      .executeWithdrawal(new BN(123456))
      .accounts({
        vault: vaultPda,
        proposal: proposal0Pda,
        authority: authorityPda,
        destination: signer3.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    const afterBalance = await provider.connection.getBalance(
      signer3.publicKey
    );
    expect(afterBalance - beforeBalance).to.equal(0.5 * LAMPORTS_PER_SOL);
  });

  it("rotates TOTP and release nonce", async () => {
    // After one successful withdrawal, releaseNonce should be 1 and
    // totpCode should be 1 * 7 + 111111 = 111118.
    const vaultAcc: any = await program.account.vaultState.fetch(vaultPda);
    expect(vaultAcc.releaseNonce.toNumber()).to.equal(1);
    expect(vaultAcc.totpCode.toNumber()).to.equal(1 * 7 + 111111);
  });

  it("fails with wrong TOTP code", async () => {
    // Derive PDA for second proposal (id = 1).
    const buf = Buffer.alloc(8);
    buf.writeBigUInt64LE(1n);
    const [proposal1Pda] = PublicKey.findProgramAddressSync(
      [Buffer.from("proposal"), vaultPda.toBuffer(), buf],
      programId
    );

    // Create a new proposal and approve it.
    await program.methods
      .createProposal(
        signer3.publicKey,
        new BN(0.5 * LAMPORTS_PER_SOL)
      )
      .accounts({
        proposer: creator,
        vault: vaultPda,
        proposal: proposal1Pda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    await program.methods
      .approveProposal()
      .accounts({
        vault: vaultPda,
        proposal: proposal1Pda,
        approver: signer2.publicKey,
      })
      .signers([signer2])
      .rpc();

    try {
      await program.methods
        .executeWithdrawal(new BN(999999))
        .accounts({
          vault: vaultPda,
          proposal: proposal1Pda,
          authority: authorityPda,
          destination: signer3.publicKey,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .rpc();
      expect.fail("Expected executeWithdrawal to fail with Invalid2FACode");
    } catch (err: any) {
      const logs: string[] =
        err.logs ?? err.error?.logs ?? err.transactionLogs ?? [];
      const hasInvalid = logs.some((l) => l.includes("Invalid 2FA code"));
      expect(hasInvalid).to.equal(true);
    }
  });
});
