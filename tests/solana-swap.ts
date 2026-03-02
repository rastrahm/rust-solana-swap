import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import {
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  TOKEN_PROGRAM_ID,
  Account as TokenAccount,
} from "@solana/spl-token";
import { SolanaSwap } from "../target/types/solana_swap";
import { Keypair, PublicKey } from "@solana/web3.js";
import { expect } from "chai";

describe("solana-swap", () => {
  anchor.setProvider(anchor.AnchorProvider.env());

  const wallet = new anchor.Wallet(Keypair.generate());
  const program = anchor.workspace.solanaSwap as Program<SolanaSwap>;

  let mintA: PublicKey;
  let mintB: PublicKey;
  let vaultA: PublicKey;
  let vaultB: PublicKey;
  let market: PublicKey;
  let bump: number;

  let userTokenAAccount: TokenAccount;
  let userTokenBAccount: TokenAccount;
  let adminTokenAAccount: TokenAccount;
  let adminTokenBAccount: TokenAccount;

  const DECIMALS_A = 6;
  const DECIMALS_B = 6;
  const PRICE_DECIMAL_FACTOR = 10 ** 6;
  const INITIAL_PRICE = new anchor.BN(1 * PRICE_DECIMAL_FACTOR); // 1.0

  const admin = wallet.payer;
  const user = Keypair.generate();

  before(async () => {
    const connection = anchor.getProvider().connection;

    // Airdrop SOL al admin y al usuario para pagar transacciones y rent
    const adminAirdrop = await connection.requestAirdrop(
      admin.publicKey,
      200 * anchor.web3.LAMPORTS_PER_SOL
    );
    await connection.confirmTransaction({
      signature: adminAirdrop,
      blockhash: (await connection.getLatestBlockhash()).blockhash,
      lastValidBlockHeight: (await connection.getLatestBlockhash())
        .lastValidBlockHeight,
    });

    const userAirdrop = await connection.requestAirdrop(
      user.publicKey,
      200 * anchor.web3.LAMPORTS_PER_SOL
    );
    await connection.confirmTransaction({
      signature: userAirdrop,
      blockhash: (await connection.getLatestBlockhash()).blockhash,
      lastValidBlockHeight: (await connection.getLatestBlockhash())
        .lastValidBlockHeight,
    });

    // Crear los dos mints (Token A y Token B)
    mintA = await createMint(
      connection,
      admin,
      admin.publicKey,
      null,
      DECIMALS_A,
      undefined,
      undefined,
      TOKEN_PROGRAM_ID
    );

    mintB = await createMint(
      connection,
      admin,
      admin.publicKey,
      null,
      DECIMALS_B,
      undefined,
      undefined,
      TOKEN_PROGRAM_ID
    );

    // Derivar PDAs del market y vaults
    const [marketPda, marketBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("market"), mintA.toBuffer(), mintB.toBuffer()],
      program.programId
    );
    market = marketPda;
    bump = marketBump;

    const [vaultAPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault_a"), market.toBuffer()],
      program.programId
    );
    vaultA = vaultAPda;

    const [vaultBPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault_b"), market.toBuffer()],
      program.programId
    );
    vaultB = vaultBPda;

    // Crear Associated Token Accounts para admin y usuario
    adminTokenAAccount = await getOrCreateAssociatedTokenAccount(
      connection,
      admin,
      mintA,
      admin.publicKey
    );
    adminTokenBAccount = await getOrCreateAssociatedTokenAccount(
      connection,
      admin,
      mintB,
      admin.publicKey
    );
    userTokenAAccount = await getOrCreateAssociatedTokenAccount(
      connection,
      admin,
      mintA,
      user.publicKey
    );
    userTokenBAccount = await getOrCreateAssociatedTokenAccount(
      connection,
      admin,
      mintB,
      user.publicKey
    );

    // Mintear tokens de prueba
    const MINT_AMOUNT = 1_000_000 * 10 ** DECIMALS_A;

    await mintTo(
      connection,
      admin,
      mintA,
      adminTokenAAccount.address,
      admin.publicKey,
      MINT_AMOUNT
    );
    await mintTo(
      connection,
      admin,
      mintB,
      adminTokenBAccount.address,
      admin.publicKey,
      MINT_AMOUNT
    );
    await mintTo(
      connection,
      admin,
      mintA,
      userTokenAAccount.address,
      admin.publicKey,
      MINT_AMOUNT
    );
    await mintTo(
      connection,
      admin,
      mintB,
      userTokenBAccount.address,
      admin.publicKey,
      MINT_AMOUNT
    );
  });

  it("Debería inicializar el mercado", async () => {
    const tx = await program.methods
      .initializeMarket(INITIAL_PRICE, DECIMALS_A, DECIMALS_B, bump)
      .accounts({
        market: market,
        tokenMintA: mintA,
        tokenMintB: mintB,
        vaultA: vaultA,
        vaultB: vaultB,
        authority: admin.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
      })
      .signers([admin])
      .rpc();

    console.log("  TX initialize_market:", tx);

    const marketAccount = await program.account.marketAccount.fetch(market);

    expect(marketAccount.authority.toString()).to.equal(
      admin.publicKey.toString()
    );
    expect(marketAccount.tokenMintA.toString()).to.equal(mintA.toString());
    expect(marketAccount.tokenMintB.toString()).to.equal(mintB.toString());
    expect(marketAccount.price.eq(INITIAL_PRICE)).to.be.true;
    expect(marketAccount.decimalsA).to.equal(DECIMALS_A);
    expect(marketAccount.decimalsB).to.equal(DECIMALS_B);
    expect(marketAccount.bump).to.equal(bump);
  });

  it("Debería actualizar el precio a 2.5", async () => {
    const newPrice = new anchor.BN(2.5 * PRICE_DECIMAL_FACTOR);

    const tx = await program.methods
      .setPrice(newPrice)
      .accounts({
        market: market,
        tokenMintA: mintA,
        tokenMintB: mintB,
        authority: admin.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([admin])
      .rpc();

    console.log("  TX set_price:", tx);

    const marketAccount = await program.account.marketAccount.fetch(market);
    expect(marketAccount.price.eq(newPrice)).to.be.true;
  });

  it("Debería agregar liquidez (1000 Token A + 1000 Token B)", async () => {
    const connection = anchor.getProvider().connection;
    const amountA = new anchor.BN(1000 * 10 ** DECIMALS_A);
    const amountB = new anchor.BN(1000 * 10 ** DECIMALS_B);

    const balanceAdminABefore = (
      await connection.getTokenAccountBalance(adminTokenAAccount.address)
    ).value.uiAmount;
    const balanceAdminBBefore = (
      await connection.getTokenAccountBalance(adminTokenBAccount.address)
    ).value.uiAmount;

    console.log("  Admin Token A antes:", balanceAdminABefore);
    console.log("  Admin Token B antes:", balanceAdminBBefore);

    const tx = await program.methods
      .addLiquidity(amountA, amountB)
      .accounts({
        market: market,
        tokenMintA: mintA,
        tokenMintB: mintB,
        vaultA: vaultA,
        vaultB: vaultB,
        authorityTokenA: adminTokenAAccount.address,
        authorityTokenB: adminTokenBAccount.address,
        authority: admin.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([admin])
      .rpc();

    console.log("  TX add_liquidity:", tx);

    const balanceVaultA = (
      await connection.getTokenAccountBalance(vaultA)
    ).value.uiAmount;
    const balanceVaultB = (
      await connection.getTokenAccountBalance(vaultB)
    ).value.uiAmount;

    console.log("  Vault A después:", balanceVaultA);
    console.log("  Vault B después:", balanceVaultB);

    expect(balanceVaultA).to.equal(1000);
    expect(balanceVaultB).to.equal(1000);

    const balanceAdminAAfter = (
      await connection.getTokenAccountBalance(adminTokenAAccount.address)
    ).value.uiAmount;
    const balanceAdminBAfter = (
      await connection.getTokenAccountBalance(adminTokenBAccount.address)
    ).value.uiAmount;

    expect(balanceAdminAAfter).to.equal(balanceAdminABefore! - 1000);
    expect(balanceAdminBAfter).to.equal(balanceAdminBBefore! - 1000);
  });

  it("Debería hacer swap A→B: 100 Token A → 250 Token B (precio 2.5)", async () => {
    const connection = anchor.getProvider().connection;
    const swapAmount = new anchor.BN(100 * 10 ** DECIMALS_A);

    const userABefore = (
      await connection.getTokenAccountBalance(userTokenAAccount.address)
    ).value.uiAmount!;
    const userBBefore = (
      await connection.getTokenAccountBalance(userTokenBAccount.address)
    ).value.uiAmount!;

    console.log("  User Token A antes:", userABefore);
    console.log("  User Token B antes:", userBBefore);

    const tx = await program.methods
      .swap(swapAmount, true)
      .accounts({
        market: market,
        tokenMintA: mintA,
        tokenMintB: mintB,
        vaultA: vaultA,
        vaultB: vaultB,
        userTokenA: userTokenAAccount.address,
        userTokenB: userTokenBAccount.address,
        user: user.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([user])
      .rpc();

    console.log("  TX swap A→B:", tx);

    const userAAfter = (
      await connection.getTokenAccountBalance(userTokenAAccount.address)
    ).value.uiAmount!;
    const userBAfter = (
      await connection.getTokenAccountBalance(userTokenBAccount.address)
    ).value.uiAmount!;

    console.log("  User Token A después:", userAAfter);
    console.log("  User Token B después:", userBAfter);

    // Usuario envió 100 Token A
    expect(userAAfter).to.equal(userABefore - 100);
    // Usuario recibió 100 * 2.5 = 250 Token B
    expect(userBAfter).to.equal(userBBefore + 250);
  });

  it("Debería hacer swap B→A: 250 Token B → 100 Token A (precio 2.5)", async () => {
    const connection = anchor.getProvider().connection;
    const swapAmount = new anchor.BN(250 * 10 ** DECIMALS_B);

    const userABefore = (
      await connection.getTokenAccountBalance(userTokenAAccount.address)
    ).value.uiAmount!;
    const userBBefore = (
      await connection.getTokenAccountBalance(userTokenBAccount.address)
    ).value.uiAmount!;

    console.log("  User Token A antes:", userABefore);
    console.log("  User Token B antes:", userBBefore);

    const tx = await program.methods
      .swap(swapAmount, false)
      .accounts({
        market: market,
        tokenMintA: mintA,
        tokenMintB: mintB,
        vaultA: vaultA,
        vaultB: vaultB,
        userTokenA: userTokenAAccount.address,
        userTokenB: userTokenBAccount.address,
        user: user.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([user])
      .rpc();

    console.log("  TX swap B→A:", tx);

    const userAAfter = (
      await connection.getTokenAccountBalance(userTokenAAccount.address)
    ).value.uiAmount!;
    const userBAfter = (
      await connection.getTokenAccountBalance(userTokenBAccount.address)
    ).value.uiAmount!;

    console.log("  User Token A después:", userAAfter);
    console.log("  User Token B después:", userBAfter);

    // Usuario envió 250 Token B
    expect(userBAfter).to.equal(userBBefore - 250);
    // Usuario recibió 250 / 2.5 = 100 Token A
    expect(userAAfter).to.equal(userABefore + 100);
  });

  it("Debería fallar al hacer swap con amount 0", async () => {
    try {
      await program.methods
        .swap(new anchor.BN(0), true)
        .accounts({
          market: market,
          tokenMintA: mintA,
          tokenMintB: mintB,
          vaultA: vaultA,
          vaultB: vaultB,
          userTokenA: userTokenAAccount.address,
          userTokenB: userTokenBAccount.address,
          user: user.publicKey,
          systemProgram: anchor.web3.SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .signers([user])
        .rpc();

      expect.fail("Debería haber lanzado error por amount 0");
    } catch (err: any) {
      console.log("  Error esperado:", err.error?.errorMessage || err.message);
      expect(err.error?.errorCode?.code).to.equal("ZeroAmount");
    }
  });

  it("Debería fallar si un usuario no autorizado intenta cambiar el precio", async () => {
    try {
      await program.methods
        .setPrice(new anchor.BN(5 * PRICE_DECIMAL_FACTOR))
        .accounts({
          market: market,
          tokenMintA: mintA,
          tokenMintB: mintB,
          authority: user.publicKey,
          systemProgram: anchor.web3.SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .signers([user])
        .rpc();

      expect.fail("Debería haber lanzado error por usuario no autorizado");
    } catch (err: any) {
      console.log("  Error esperado:", err.error?.errorMessage || err.message);
      expect(err.error?.errorCode?.code).to.equal("ConstraintHasOne");
    }
  });
});
