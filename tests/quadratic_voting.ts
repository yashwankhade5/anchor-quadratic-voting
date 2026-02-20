import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { QuadraticVoting } from "../target/types/quadratic_voting";
import { PublicKey, SystemProgram } from "@solana/web3.js";
import {
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { expect } from "chai";
import BN from "bn.js";

describe("quadratic_voting", () => {
  // Configure the client to use the local cluster.
    const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.quadraticVoting as Program<QuadraticVoting>;

const wallet = provider.wallet as anchor.Wallet;

  const daoName = "First-Dao";
  let mint: PublicKey;
  let voterAtaAddress: PublicKey;

  const [daoPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("dao"), wallet.publicKey.toBuffer(), Buffer.from(daoName)],
    program.programId,
  );


  const proposalIndex = new BN(1);
  const [proposalPda] = PublicKey.findProgramAddressSync(
    [
      Buffer.from("proposal"),
      daoPda.toBuffer(),
      proposalIndex.toArrayLike(Buffer, "le", 8),
    ],
    program.programId,
  );

  const [votePda] = PublicKey.findProgramAddressSync(
    [Buffer.from("vote"), wallet.publicKey.toBuffer(), proposalPda.toBuffer()],
    program.programId,
  );

  before(async () => {

    mint = await createMint(
      provider.connection,
      wallet.payer,
      wallet.publicKey,
      null,
      6,
    );

   
    const ata = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      wallet.payer,
      mint,
      wallet.publicKey,
    );
    voterAtaAddress = ata.address;

    await mintTo(
      provider.connection,
      wallet.payer,
      mint,
      voterAtaAddress,
      wallet.publicKey,
      100_000_000,
    );
  });

  it("initializes DAO", async () => {
    await program.methods
      .initDao({
        daoName,
        voteTokenMint: mint,
      })
      .accountsStrict({
        signer: wallet.publicKey,
        dao: daoPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const daoAccount = await program.account.dao.fetch(daoPda);
    expect(daoAccount.daoName).to.equal(daoName);
    expect(daoAccount.authority.toBase58()).to.equal(
      wallet.publicKey.toBase58(),
    );
    expect(daoAccount.proposalCount).to.equal(0);
    expect(daoAccount.tokenMint.toBase58()).to.equal(mint.toBase58());
  });

  it("creates a proposal", async () => {
    await program.methods
      .initProposal({
        daoName,
        daoCreator: wallet.publicKey,
        proposalName: "proposalname",
        proposalDescription: "testing the contract",
      })
      .accountsStrict({
        signer: wallet.publicKey,
        dao: daoPda,
        proposal: proposalPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const proposalAccount = await program.account.proposal.fetch(proposalPda);
    expect(proposalAccount.proposalName).to.equal("proposalname");
    expect(proposalAccount.proposalDiscrption).to.equal(
      "testing the contract",
    );
    expect(proposalAccount.authority.toBase58()).to.equal(
      wallet.publicKey.toBase58(),
    );
    expect(proposalAccount.voteYes.toNumber()).to.equal(0);
    expect(proposalAccount.voteNo.toNumber()).to.equal(0);

    const daoAccount = await program.account.dao.fetch(daoPda);
    expect(daoAccount.proposalCount).to.equal(1);
  });

  it("cast vote", async () => {
    await program.methods
      .castVote({
        daoName,
        daoCreator: wallet.publicKey,
        proposalIndex,
        vote: { yes: {} },
      })
      .accountsStrict({
        voter: wallet.publicKey,
        dao: daoPda,
        proposal: proposalPda,
        vote: votePda,
        voteTokenMint: mint,
        voterAta: voterAtaAddress,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const voteAccount = await program.account.vote.fetch(votePda);
    expect(voteAccount.authority.toBase58()).to.equal(
      wallet.publicKey.toBase58(),
    );
   
    expect(voteAccount.voteCredit.toNumber()).to.equal(10000);

    const proposalAccount = await program.account.proposal.fetch(proposalPda);
    expect(proposalAccount.voteYes.toNumber()).to.equal(10000);
    expect(proposalAccount.voteNo.toNumber()).to.equal(0);
  });
});

