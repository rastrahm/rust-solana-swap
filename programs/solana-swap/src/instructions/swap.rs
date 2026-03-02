use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

use crate::errors::SwapError;
use crate::state::MarketAccount;

/// Factor de precisión para el precio (6 decimales).
/// Un precio de 1_000_000 equivale a 1.0, 2_500_000 equivale a 2.5.
const PRICE_DECIMAL_FACTOR: u128 = 1_000_000;

/// @notice Ejecuta un swap entre Token A y Token B (o viceversa).
/// @dev El usuario envía tokens al vault correspondiente y recibe tokens del otro vault.
///      La cantidad de salida se calcula según el precio del mercado.
///      El vault firma la transferencia de salida usando las seeds del PDA del market.
/// @param ctx Contexto con las cuentas: market, vaults, user token accounts.
/// @param amount Cantidad de tokens de entrada (en unidades mínimas del token).
/// @param a_to_b Si es true: usuario envía Token A y recibe Token B.
///               Si es false: usuario envía Token B y recibe Token A.
/// @return Result<()> Ok si el swap fue exitoso.
pub fn swap(ctx: Context<Swap>, amount: u64, a_to_b: bool) -> Result<()> {
    require!(amount > 0, SwapError::ZeroAmount);
    require!(ctx.accounts.market.price > 0, SwapError::PriceNotSet);

    let market = &ctx.accounts.market;

    let signer_seeds: &[&[&[u8]]] = &[&[
        b"market",
        market.token_mint_a.as_ref(),
        market.token_mint_b.as_ref(),
        &[market.bump],
    ]];

    if a_to_b {
        // Usuario envía Token A → recibe Token B
        let cpi_in = Transfer {
            from: ctx.accounts.user_token_a.to_account_info(),
            to: ctx.accounts.vault_a.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };
        token::transfer(
            CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_in),
            amount,
        )?;

        let amount_b = (amount as u128)
            .checked_mul(market.price as u128)
            .ok_or(SwapError::CalculationOverflow)?
            .checked_mul(10u128.pow(market.decimals_b as u32))
            .ok_or(SwapError::CalculationOverflow)?
            .checked_div(PRICE_DECIMAL_FACTOR)
            .ok_or(SwapError::CalculationOverflow)?
            .checked_div(10u128.pow(market.decimals_a as u32))
            .ok_or(SwapError::CalculationOverflow)? as u64;

        require!(amount_b > 0, SwapError::AmountOutTooSmall);
        require!(
            ctx.accounts.vault_b.amount >= amount_b,
            SwapError::InsufficientLiquidity
        );

        let cpi_out = Transfer {
            from: ctx.accounts.vault_b.to_account_info(),
            to: ctx.accounts.user_token_b.to_account_info(),
            authority: ctx.accounts.market.to_account_info(),
        };
        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                cpi_out,
                signer_seeds,
            ),
            amount_b,
        )?;
    } else {
        // Usuario envía Token B → recibe Token A
        let cpi_in = Transfer {
            from: ctx.accounts.user_token_b.to_account_info(),
            to: ctx.accounts.vault_b.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };
        token::transfer(
            CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_in),
            amount,
        )?;

        let amount_a = (amount as u128)
            .checked_mul(PRICE_DECIMAL_FACTOR)
            .ok_or(SwapError::CalculationOverflow)?
            .checked_mul(10u128.pow(market.decimals_a as u32))
            .ok_or(SwapError::CalculationOverflow)?
            .checked_div(market.price as u128)
            .ok_or(SwapError::CalculationOverflow)?
            .checked_div(10u128.pow(market.decimals_b as u32))
            .ok_or(SwapError::CalculationOverflow)? as u64;

        require!(amount_a > 0, SwapError::AmountOutTooSmall);
        require!(
            ctx.accounts.vault_a.amount >= amount_a,
            SwapError::InsufficientLiquidity
        );

        let cpi_out = Transfer {
            from: ctx.accounts.vault_a.to_account_info(),
            to: ctx.accounts.user_token_a.to_account_info(),
            authority: ctx.accounts.market.to_account_info(),
        };
        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                cpi_out,
                signer_seeds,
            ),
            amount_a,
        )?;
    }

    Ok(())
}

#[derive(Accounts)]
pub struct Swap<'info> {
    pub token_mint_a: Account<'info, Mint>,
    pub token_mint_b: Account<'info, Mint>,

    #[account(
        mut,
        seeds = [b"market", token_mint_a.key().as_ref(), token_mint_b.key().as_ref()],
        bump,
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
    pub user_token_a: Account<'info, TokenAccount>,

    #[account(mut)]
    pub user_token_b: Account<'info, TokenAccount>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}
