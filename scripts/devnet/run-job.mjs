// Runs two complete jobs (one pass, one fail) against the AgentGrid escrow on
// Solana Devnet and prints an explorer link for every transaction.
//
//   node run-job.mjs [path/to/deployer.json]
//
// The deployer is the program's upgrade authority and becomes the config
// admin. Role keys (checker, fee receiver, buyer, seller) and the test mint
// are throwaway Devnet keys kept in .state/ (never committed), so reruns reuse
// the same config.
import { readFileSync, writeFileSync, mkdirSync, existsSync } from "node:fs";
import { createHash } from "node:crypto";
import { homedir } from "node:os";
import anchor from "@anchor-lang/core";
import {
  Connection, Keypair, PublicKey, SystemProgram, Transaction, sendAndConfirmTransaction,
  LAMPORTS_PER_SOL,
} from "@solana/web3.js";
import {
  createMint, getOrCreateAssociatedTokenAccount, mintTo, getAccount, TOKEN_PROGRAM_ID,
} from "@solana/spl-token";

const { AnchorProvider, Program, Wallet, BN } = anchor;

const RPC = process.env.RPC_URL ?? "https://api.devnet.solana.com";
const DEPLOYER = process.argv[2] ?? `${homedir()}/.config/solana/agentgrid-devnet.json`;
const IDL_PATH = new URL("../../target/idl/agentgrid_escrow.json", import.meta.url);
const STATE_DIR = new URL("./.state/", import.meta.url);
const DECIMALS = 6;
const TOKEN = 10 ** DECIMALS;

const explorer = (sig) => `https://explorer.solana.com/tx/${sig}?cluster=devnet`;
const loadKey = (p) => Keypair.fromSecretKey(Uint8Array.from(JSON.parse(readFileSync(p, "utf8"))));
const sha256 = (text) => [...createHash("sha256").update(text).digest()];
const log = (step, sig) => console.log(`${step.padEnd(28)} ${explorer(sig)}`);

const connection = new Connection(RPC, "confirmed");
const deployer = loadKey(DEPLOYER);
const idl = JSON.parse(readFileSync(IDL_PATH, "utf8"));
const provider = new AnchorProvider(connection, new Wallet(deployer), { commitment: "confirmed" });
const program = new Program(idl, provider);
const pda = (...seeds) => PublicKey.findProgramAddressSync(seeds, program.programId)[0];

// ---------- throwaway role keys and mint, kept between runs ----------
mkdirSync(STATE_DIR, { recursive: true });
const roleKey = (name) => {
  const file = new URL(`${name}.json`, STATE_DIR);
  if (!existsSync(file)) writeFileSync(file, JSON.stringify([...Keypair.generate().secretKey]), { mode: 0o600 });
  return loadKey(file);
};
const [checker, feeReceiver, buyer, seller] = ["checker", "fee-receiver", "buyer", "seller"].map(roleKey);

async function topUp(who, sol) {
  const have = await connection.getBalance(who.publicKey);
  if (have >= sol * LAMPORTS_PER_SOL * 0.5) return;
  const tx = new Transaction().add(SystemProgram.transfer({
    fromPubkey: deployer.publicKey, toPubkey: who.publicKey, lamports: sol * LAMPORTS_PER_SOL,
  }));
  await sendAndConfirmTransaction(connection, tx, [deployer]);
}

async function main() {
  console.log(`program  ${program.programId.toBase58()}`);
  console.log(`deployer ${deployer.publicKey.toBase58()} (${(await connection.getBalance(deployer.publicKey)) / LAMPORTS_PER_SOL} SOL)`);
  for (const k of [checker, buyer, seller, feeReceiver]) await topUp(k, 0.05);

  const configPda = pda(Buffer.from("config"));
  let mint;
  const mintFile = new URL("mint.json", STATE_DIR);
  if (existsSync(mintFile)) {
    mint = new PublicKey(JSON.parse(readFileSync(mintFile, "utf8")));
  } else {
    // Test stand-in for USDC: 6 decimals, no freeze authority, no extensions.
    mint = await createMint(connection, deployer, deployer.publicKey, null, DECIMALS);
    writeFileSync(mintFile, JSON.stringify(mint.toBase58()));
  }
  console.log(`mint     ${mint.toBase58()}`);

  const ata = async (owner) =>
    (await getOrCreateAssociatedTokenAccount(connection, deployer, mint, owner.publicKey)).address;
  const [buyerAta, sellerAta, feeAta] = [await ata(buyer), await ata(seller), await ata(feeReceiver)];
  for (const a of [buyerAta, sellerAta]) {
    if ((await getAccount(connection, a)).amount < BigInt(5 * TOKEN)) {
      await mintTo(connection, deployer, mint, a, deployer, 10 * TOKEN);
    }
  }

  if (!(await connection.getAccountInfo(configPda))) {
    const programData = PublicKey.findProgramAddressSync(
      [program.programId.toBuffer()],
      new PublicKey("BPFLoaderUpgradeab1e11111111111111111111111"),
    )[0];
    const sig = await program.methods
      .initializeConfig(checker.publicKey, feeReceiver.publicKey, new BN(3600))
      .accountsPartial({
        admin: deployer.publicKey, config: configPda, mint, program: program.programId,
        programData, systemProgram: SystemProgram.programId,
      })
      .rpc();
    log("initialize_config", sig);
  }

  const balances = async () => ({
    buyer: Number((await getAccount(connection, buyerAta)).amount) / TOKEN,
    seller: Number((await getAccount(connection, sellerAta)).amount) / TOKEN,
    fee: Number((await getAccount(connection, feeAta)).amount) / TOKEN,
  });

  for (const passed of [true, false]) {
    const jobId = new BN(Date.now());
    const job = pda(Buffer.from("job"), buyer.publicKey.toBuffer(), jobId.toArrayLike(Buffer, "le", 8));
    const vault = pda(Buffer.from("vault"), job.toBuffer());
    const before = await balances();
    console.log(`\njob ${jobId.toString()} (${passed ? "pass" : "fail"} path)  ${job.toBase58()}`);

    log("create_job (price 1.0)", await program.methods
      .createJob({
        jobId, price: new BN(TOKEN), deposit: new BN(TOKEN / 20),
        specHash: sha256("Implement fizzbuzz(n) returning strings 1..n"),
        testsHash: sha256("hidden tests v1"),
        deliverWindow: new BN(600), verdictWindow: new BN(3600),
        expectedChecker: checker.publicKey, expectedFeeReceiver: feeReceiver.publicKey,
      })
      .accountsPartial({
        buyer: buyer.publicKey, config: configPda, mint, job, vault, buyerToken: buyerAta,
        tokenProgram: TOKEN_PROGRAM_ID, systemProgram: SystemProgram.programId,
      })
      .signers([buyer]).rpc());
    log("award", await program.methods.award(seller.publicKey)
      .accountsPartial({ buyer: buyer.publicKey, job }).signers([buyer]).rpc());
    log("accept (deposit 0.05)", await program.methods.accept()
      .accountsPartial({ seller: seller.publicKey, job, mint, vault, sellerToken: sellerAta, tokenProgram: TOKEN_PROGRAM_ID })
      .signers([seller]).rpc());
    log("deliver", await program.methods.deliver(sha256("seller code v1"))
      .accountsPartial({ seller: seller.publicKey, job }).signers([seller]).rpc());
    log(`post_verdict (${passed ? "pass" : "fail"})`, await program.methods.postVerdict(passed, sha256("sandbox log"))
      .accountsPartial({ checker: checker.publicKey, job, vault }).signers([checker]).rpc());

    const claimers = passed ? [[seller, sellerAta]] : [[feeReceiver, feeAta], [buyer, buyerAta]];
    for (const [who, dest] of claimers) {
      log(`claim (${who === seller ? "seller" : who === buyer ? "buyer" : "fee receiver"})`, await program.methods.claim()
        .accountsPartial({
          claimer: who.publicKey, job, mint, vault, destination: dest, buyer: buyer.publicKey, tokenProgram: TOKEN_PROGRAM_ID,
        })
        .signers([who]).rpc());
    }

    const after = await balances();
    const record = await program.account.job.fetch(job);
    const vaultGone = (await connection.getAccountInfo(vault)) === null;
    console.log(`state ${Object.keys(record.state)[0]}, vault closed: ${vaultGone}`);
    console.log(`buyer ${before.buyer} -> ${after.buyer}, seller ${before.seller} -> ${after.seller}, fee ${before.fee} -> ${after.fee}`);
    const want = passed
      ? { buyer: before.buyer - 1, seller: before.seller + 1, fee: before.fee }
      : { buyer: before.buyer, seller: before.seller - 0.05, fee: before.fee + 0.05 };
    const ok = vaultGone && Object.keys(want).every((k) => Math.abs(after[k] - want[k]) < 1e-9);
    if (!ok) throw new Error(`unexpected result: ${JSON.stringify({ want, after, vaultGone })}`);
    console.log("OK");
  }
}

main().catch((e) => { console.error(e); process.exit(1); });
