import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Vault } from "../target/types/vault";

describe("vault", async () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());
  const program = anchor.workspace.vault as Program<Vault>;
  const provider = anchor.AnchorProvider.local();

  const authority_key = anchor.web3.Keypair.generate();
  const vault_pda = await anchor.web3.PublicKey.findProgramAddress(
    [Buffer.from("vault"), authority_key.publicKey.toBuffer()],
    program.programId
  );

  before("make an airdrop", async () => {
    //airdrop sol
    await provider.connection.confirmTransaction(
      await provider.connection.requestAirdrop(
        vault_pda[0],
        10 * anchor.web3.LAMPORTS_PER_SOL
      )
    );
    await provider.connection.confirmTransaction(
      await provider.connection.requestAirdrop(
        authority_key.publicKey,
        10 * anchor.web3.LAMPORTS_PER_SOL
      )
    );
  });

  // it("Is initialized!", async () => {
  //   // Add your test here.
  //   const tx = await program.methods
  //     .initialize(new anchor.BN(10000))
  //     .accounts({
  //       vaultAuthority: authority_key.publicKey,
  //       vault: vault_pda[0],
  //       systemProgram: anchor.web3.SystemProgram.programId,
  //     })
  //     .signers([authority_key])
  //     .rpc({ commitment: "confirmed" });
  //   const lamportsAfter = (
  //     await program.account.vaultAccount.getAccountInfo(vault_pda[0])
  //   ).lamports;
  //   console.log("lamports: ", lamportsAfter);
  // });

  it("Withdraw money", async () => {
    const lamportsBefore = (
      await program.account.vaultAccount.getAccountInfo(vault_pda[0])
    ).lamports;
    console.log("lamports: ", lamportsBefore);
 
    const tx = await program.methods
      .withdraw(new anchor.BN(10000))
      .accounts({
        vaultAuthority: authority_key.publicKey,
        vault: vault_pda[0],
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([authority_key])
      .rpc({ commitment: "confirmed" });

    const lamportsAfter = (
      await program.account.vaultAccount.getAccountInfo(vault_pda[0])
    ).lamports;
    console.log("lamports: ", lamportsAfter);
  });
});
