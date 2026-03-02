use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("3MLeixaVrXWkJa5zvifLRdmbGX491K9FpHckcDrDSzHS");

#[program]
pub mod solana_swap {
    use super::*;

    /// @notice Inicializa un nuevo mercado de swap.
    /// @param price Precio inicial (6 decimales de precisión).
    /// @param decimals_a Decimales del Token A.
    /// @param decimals_b Decimales del Token B.
    /// @param bump Bump seed del PDA.
    pub fn initialize_market(
        ctx: Context<InitializeMarket>,
        price: u64,
        decimals_a: u8,
        decimals_b: u8,
        bump: u8,
    ) -> Result<()> {
        instructions::initialize_market::initialize_market(ctx, price, decimals_a, decimals_b, bump)
    }

    /// @notice Actualiza el precio del mercado.
    /// @param price Nuevo precio (6 decimales de precisión).
    pub fn set_price(ctx: Context<SetPrice>, price: u64) -> Result<()> {
        instructions::set_price::set_price(ctx, price)
    }

    /// @notice Agrega liquidez depositando tokens en los vaults.
    /// @param amount_a Cantidad de Token A a depositar.
    /// @param amount_b Cantidad de Token B a depositar.
    pub fn add_liquidity(ctx: Context<AddLiquidity>, amount_a: u64, amount_b: u64) -> Result<()> {
        instructions::add_liquidity::add_liquidity(ctx, amount_a, amount_b)
    }

    /// @notice Ejecuta un swap entre Token A y Token B.
    /// @param amount Cantidad de tokens de entrada.
    /// @param a_to_b true = A→B, false = B→A.
    pub fn swap(ctx: Context<Swap>, amount: u64, a_to_b: bool) -> Result<()> {
        instructions::swap::swap(ctx, amount, a_to_b)
    }
}
