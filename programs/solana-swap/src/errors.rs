use anchor_lang::prelude::*;

/// Errores personalizados del programa de swap.
///
/// Anchor los convierte automáticamente en códigos de error on-chain.
/// Cada variante tiene un mensaje descriptivo para facilitar el debugging.
#[error_code]
pub enum SwapError {
    #[msg("No tienes autorización para ejecutar esta acción.")]
    Unauthorized,

    #[msg("El precio de intercambio no ha sido configurado (es cero).")]
    PriceNotSet,

    #[msg("La cantidad resultante del swap es demasiado pequeña (cero).")]
    AmountOutTooSmall,

    #[msg("El precio es inválido para el swap inverso (división por cero).")]
    InvalidPriceForReverseSwap,

    #[msg("La cantidad debe ser mayor que cero.")]
    ZeroAmount,

    #[msg("Desbordamiento aritmético durante el cálculo.")]
    CalculationOverflow,

    #[msg("Liquidez insuficiente en el vault para completar el swap.")]
    InsufficientLiquidity,
}
