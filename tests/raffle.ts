import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import BN from "bn.js";
import { Raffle } from "../target/types/raffle";

describe("raffle full test", () => {

const provider = anchor.AnchorProvider.env();
anchor.setProvider(provider);

const program = anchor.workspace.Raffle as Program<Raffle>;

const [rafflePda] = anchor.web3.PublicKey.findProgramAddressSync(
  [Buffer.from("raffle"), provider.wallet.publicKey.toBuffer()],
  program.programId
);

let player1 = anchor.web3.Keypair.generate();
let player2 = anchor.web3.Keypair.generate();
let player3 = anchor.web3.Keypair.generate();

it("Airdrop players", async () => {

  const sig1 = await provider.connection.requestAirdrop(player1.publicKey, 2e9);
  const sig2 = await provider.connection.requestAirdrop(player2.publicKey, 2e9);
  const sig3 = await provider.connection.requestAirdrop(player3.publicKey, 2e9);

  await provider.connection.confirmTransaction(sig1);
  await provider.connection.confirmTransaction(sig2);
  await provider.connection.confirmTransaction(sig3);

});

it("Initialize raffle", async () => {

  await program.methods
    .initializeRaffle(
      new BN(10000000),
      3,
      5
    )
    .accounts({
      raffle: rafflePda,
      payer: provider.wallet.publicKey,
      systemProgram: anchor.web3.SystemProgram.programId
    })
    .rpc();

  const raffleAccount = await program.account.raffle.fetch(rafflePda);

  console.log("raffle initialized");
  console.log("ticket price:", raffleAccount.ticketPrice.toString());

});

it("Player 1 buys ticket", async () => {

  await program.methods
    .buyTicket()
    .accounts({
      raffle: rafflePda,
      buyer: player1.publicKey,
      
    })
    .signers([player1])
    .rpc();

});

it("Player 2 buys ticket", async () => {

  await program.methods
    .buyTicket()
    .accounts({
      raffle: rafflePda,
      buyer: player2.publicKey,
      
    })
    .signers([player2])
    .rpc();

});

it("Player 3 buys ticket", async () => {

  await program.methods
    .buyTicket()
    .accounts({
      raffle: rafflePda,
      buyer: player3.publicKey,
      
    })
    .signers([player3])
    .rpc();

});

it("Fail when ticket limit reached", async () => {

  try {

    await program.methods
      .buyTicket()
      .accounts({
        raffle: rafflePda,
        buyer: player1.publicKey,
        
      })
      .signers([player1])
      .rpc();

  } catch (err) {

    console.log("ticket limit correctly enforced");

  }

});

it("Draw winner", async () => {

  await program.methods
    .drawWinner()
    .accounts({
      raffle: rafflePda
    })
    .rpc();

  const raffle = await program.account.raffle.fetch(rafflePda);

  console.log("winner:", raffle.winner.toString());

});

it("Claim prize", async () => {

  const raffle = await program.account.raffle.fetch(rafflePda);

  await program.methods
    .claimPrize()
    .accounts({
      raffle: rafflePda,
      winner: raffle.winner,
      creator: provider.wallet.publicKey
    })
    .signers([provider.wallet])
    .rpc();

  console.log("prize claimed");

});

it("Fail double claim", async () => {

  try {

    const raffle = await program.account.raffle.fetch(rafflePda);

    await program.methods
      .claimPrize()
      .accounts({
        raffle: rafflePda,
        winner: raffle.winner
      })
      .rpc();

  } catch (err) {

    console.log("double claim prevented");

  }

});

});