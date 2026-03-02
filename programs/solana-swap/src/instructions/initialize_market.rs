use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::state::MarketAccount;

/// @notice Inicializa un nuevo mercado de swap entre dos tokens SPL.
/// @dev Crea la cuenta PDA MarketAccount y los dos vaults (TokenAccount PDA)
///      que almacenarán la liquidez de Token A y Token B.
/// @param ctx Contexto con las cuentas: market, vault_a, vault_b, mints, authority.
/// @param price Precio inicial (con 6 decimales de precisión).
/// @param decimals_a Decimales del Token A.
/// @param decimals_b Decimales del Token B.
/// @param bump Bump seed del PDA del market.
/// @return Result<()> Ok si la inicialización fue exitosa.
pub fn initialize_market(
    ctx: Context<InitializeMarket>,
    price: u64,
    decimals_a: u8,
    decimals_b: u8,
    bump: u8,
) -> Result<()> {
    let market = &mut ctx.accounts.market;
    market.authority = ctx.accounts.authority.key();
    market.token_mint_a = ctx.accounts.token_mint_a.key();
    market.token_mint_b = ctx.accounts.token_mint_b.key();
    market.price = price;
    market.decimals_a = decimals_a;
    market.decimals_b = decimals_b;
    market.bump = bump;
    Ok(())
}

#[derive(Accounts)]
pub struct InitializeMarket<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + MarketAccount::INIT_SPACE,
        seeds = [b"market", token_mint_a.key().as_ref(), token_mint_b.key().as_ref()],
        bump
    )]
    pub market: Account<'info, MarketAccount>,

    pub token_mint_a: Account<'info, Mint>,
    pub token_mint_b: Account<'info, Mint>,

    #[account(
        init,
        payer = authority,
        token::mint = token_mint_a,
        token::authority = market,
        seeds = [b"vault_a", market.key().as_ref()],
        bump,
    )]
    pub vault_a: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = authority,
        token::mint = token_mint_b,
        token::authority = market,
        seeds = [b"vault_b", market.key().as_ref()],
        bump,
    )]
    pub vault_b: Account<'info, TokenAccount>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}
