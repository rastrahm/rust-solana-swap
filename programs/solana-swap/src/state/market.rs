use anchor_lang::prelude::*;

/// Cuenta PDA que almacena la configuración del mercado de swap.
///
/// Se deriva como PDA con seeds: ["market", token_mint_a, token_mint_b].
/// Su authority es el único que puede cambiar el precio y agregar liquidez.
/// Los vaults (vault_a y vault_b) usan esta cuenta como authority para
/// firmar transferencias de salida durante los swaps.
#[account]
#[derive(InitSpace)]
pub struct MarketAccount {
    /// Administrador del mercado (quien lo creó)
    pub authority: Pubkey,
    /// Mint del Token A
    pub token_mint_a: Pubkey,
    /// Mint del Token B
    pub token_mint_b: Pubkey,
    /// Precio de intercambio (Token A en términos de Token B)
    /// Usa 6 decimales de precisión: 1_000_000 = 1.0, 2_500_000 = 2.5
    pub price: u64,
    /// Decimales del Token A (para ajustar cálculos)
    pub decimals_a: u8,
    /// Decimales del Token B (para ajustar cálculos)
    pub decimals_b: u8,
    /// Bump seed del PDA del market
    pub bump: u8,
}
