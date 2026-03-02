use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token};

use crate::state::MarketAccount;

/// @notice Actualiza el precio de intercambio del mercado.
/// @dev Solo el authority original puede ejecutar esta instrucción.
///      El constraint `has_one = authority` lo garantiza a nivel de Anchor.
/// @param ctx Contexto con las cuentas: market, mints, authority.
/// @param price Nuevo precio (con 6 decimales de precisión).
/// @return Result<()> Ok si el precio se actualizó correctamente.
pub fn set_price(ctx: Context<SetPrice>, price: u64) -> Result<()> {
    let market = &mut ctx.accounts.market;
    market.price = price;
    Ok(())
}

#[derive(Accounts)]
pub struct SetPrice<'info> {
    pub token_mint_a: Account<'info, Mint>,
    pub token_mint_b: Account<'info, Mint>,

    #[account(
        mut,
        seeds = [b"market", token_mint_a.key().as_ref(), token_mint_b.key().as_ref()],
        bump,
        has_one = authority,
    )]
    pub market: Account<'info, MarketAccount>,

    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}
