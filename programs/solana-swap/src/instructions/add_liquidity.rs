use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

use crate::state::MarketAccount;

/// @notice Agrega liquidez al mercado depositando tokens en los vaults.
/// @dev El authority transfiere Token A y/o Token B desde sus cuentas personales
///      hacia los vaults del mercado. Usa CPI al Token Program.
/// @param ctx Contexto con las cuentas: market, vaults, authority token accounts.
/// @param amount_a Cantidad de Token A a depositar (0 para omitir).
/// @param amount_b Cantidad de Token B a depositar (0 para omitir).
/// @return Result<()> Ok si los depósitos fueron exitosos.
pub fn add_liquidity(ctx: Context<AddLiquidity>, amount_a: u64, amount_b: u64) -> Result<()> {
    if amount_a > 0 {
        let cpi_accounts = Transfer {
            from: ctx.accounts.authority_token_a.to_account_info(),
            to: ctx.accounts.vault_a.to_account_info(),
            authority: ctx.accounts.authority.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        token::transfer(CpiContext::new(cpi_program, cpi_accounts), amount_a)?;
    }

    if amount_b > 0 {
        let cpi_accounts = Transfer {
            from: ctx.accounts.authority_token_b.to_account_info(),
            to: ctx.accounts.vault_b.to_account_info(),
            authority: ctx.accounts.authority.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        token::transfer(CpiContext::new(cpi_program, cpi_accounts), amount_b)?;
    }

    Ok(())
}

#[derive(Accounts)]
pub struct AddLiquidity<'info> {
    pub token_mint_a: Account<'info, Mint>,
    pub token_mint_b: Account<'info, Mint>,

    #[account(
        mut,
        seeds = [b"market", token_mint_a.key().as_ref(), token_mint_b.key().as_ref()],
        bump,
        has_one = authority,
    )]
    pub market: Account<'info, MarketAccount>,

    #[account(
        mut,
        seeds = [b"vault_a", market.key().as_ref()],
        bump,
    )]
    pub vault_a: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"vault_b", market.key().as_ref()],
        bump,
    )]
    pub vault_b: Account<'info, TokenAccount>,

    #[account(mut)]
    pub authority_token_a: Account<'info, TokenAccount>,

    #[account(mut)]
    pub authority_token_b: Account<'info, TokenAccount>,

    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}
